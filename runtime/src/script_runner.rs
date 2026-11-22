// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::collections::VecDeque;
use std::fmt;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::Duration;

use nix::errno::Errno;
use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;

const PAYLOAD_SCRIPT: &str = "payload.sh";
const RECOVERY_SCRIPT: &str = "recover.sh";
const FORCE_MARKER: &str = ".force-payload";
const INFOLOG_FILENAME: &str = "SINON.log";

const TERMINATION_GRACE: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ScriptKind {
    Payload,
    Recovery,
}

impl ScriptKind {
    fn filename(self) -> &'static str {
        match self {
            Self::Payload => PAYLOAD_SCRIPT,
            Self::Recovery => RECOVERY_SCRIPT,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
struct ScriptRequest {
    kind: ScriptKind,
    mount_point: PathBuf,
    script_path: PathBuf,
    force: bool,
}

impl ScriptRequest {
    fn from_mount(mount_point: &Path, kind: ScriptKind) -> Option<Self> {
        let script_path = mount_point.join(kind.filename());

        if !script_path.is_file() {
            return None;
        }

        Some(Self {
            kind,
            mount_point: mount_point.to_owned(),
            script_path,
            force: kind == ScriptKind::Payload && mount_point.join(FORCE_MARKER).is_file(),
        })
    }
}

fn discover_script(mount_point: &Path, recovery_allowed: bool) -> Option<ScriptRequest> {
    if recovery_allowed
        && let Some(recovery) = ScriptRequest::from_mount(mount_point, ScriptKind::Recovery)
    {
        return Some(recovery);
    }

    ScriptRequest::from_mount(mount_point, ScriptKind::Payload)
}

enum InfologState {
    Running,
    Succeeded,
    Failed(i32),
    Terminated(i32),
    Unknown,
    Replaced,
}

impl From<ExitStatus> for InfologState {
    fn from(status: ExitStatus) -> Self {
        match status.code() {
            Some(0) => Self::Succeeded,
            Some(code) => Self::Failed(code),
            None => status.signal().map_or(Self::Unknown, Self::Terminated),
        }
    }
}

impl fmt::Display for InfologState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Running => formatter.write_str("Running."),
            Self::Succeeded => formatter.write_str("Finished successfully.\nExit code: 0"),
            Self::Failed(code) => {
                write!(formatter, "Finished with an error.\nExit code: {code}")
            }
            Self::Terminated(signal) => {
                write!(formatter, "Terminated by signal {signal}.")
            }
            Self::Unknown => formatter.write_str("Finished with an unknown result."),
            Self::Replaced => formatter.write_str("Stopped to run a force run payload."),
        }
    }
}

fn write_infolog(request: &ScriptRequest, state: InfologState) -> io::Result<()> {
    let path = request.mount_point.join(INFOLOG_FILENAME);
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)?;

    writeln!(file, "SINON {}", env!("CARGO_PKG_VERSION"))?;
    writeln!(file, "{}", request.kind.filename())?;
    writeln!(file)?;
    writeln!(file, "{state}")?;

    file.sync_all()
}

struct RunningScript {
    request: ScriptRequest,
    child: Child,
    process_group: Pid,
}

impl RunningScript {
    fn start(request: ScriptRequest) -> io::Result<Self> {
        let child = Command::new("/bin/sh")
            .arg(&request.script_path)
            .current_dir(&request.mount_point)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()?;

        let process_group = Pid::from_raw(child.id() as i32);
        let running = Self {
            request,
            child,
            process_group,
        };

        running.update_infolog(InfologState::Running);

        Ok(running)
    }

    fn exit_status(&mut self) -> io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    fn terminate(&mut self) -> io::Result<()> {
        if let Some(status) = self.exit_status()? {
            self.update_infolog(status.into());
            return Ok(());
        }

        if !self.signal_group(Signal::SIGTERM)? {
            let status = self.child.wait()?;
            self.update_infolog(status.into());
            return Ok(());
        }

        thread::sleep(TERMINATION_GRACE);
        self.signal_group(Signal::SIGKILL)?;
        self.child.wait()?;
        self.update_infolog(InfologState::Replaced);

        Ok(())
    }

    fn update_infolog(&self, state: InfologState) {
        let _ = write_infolog(&self.request, state);
    }

    fn signal_group(&self, signal: Signal) -> io::Result<bool> {
        match killpg(self.process_group, signal) {
            Ok(()) => Ok(true),
            Err(Errno::ESRCH) => Ok(false),
            Err(error) => Err(io::Error::from_raw_os_error(error as i32)),
        }
    }
}

pub(crate) struct ScriptRunner {
    running: Option<RunningScript>,
    waiting: VecDeque<ScriptRequest>,
}

impl ScriptRunner {
    pub(crate) fn new() -> Self {
        Self {
            running: None,
            waiting: VecDeque::new(),
        }
    }

    pub(crate) fn mounted(&mut self, mount_point: &Path, recovery_allowed: bool) -> io::Result<()> {
        let Some(request) = discover_script(mount_point, recovery_allowed) else {
            return Ok(());
        };

        if request.force {
            self.replace_running(request)
        } else {
            self.submit(request)
        }
    }

    pub(crate) fn unmounted(&mut self, mount_point: &Path) {
        self.waiting
            .retain(|request| request.mount_point != mount_point);
    }

    pub(crate) fn poll(&mut self) -> io::Result<()> {
        if let Some(running) = self.running.as_mut() {
            let Some(status) = running.exit_status()? else {
                return Ok(());
            };

            running.update_infolog(status.into());
            self.running = None;
        }

        self.start_next()
    }

    fn submit(&mut self, request: ScriptRequest) -> io::Result<()> {
        if self.running.is_some() {
            self.waiting.push_back(request);
            return Ok(());
        }

        self.start_request(request)
    }

    fn replace_running(&mut self, request: ScriptRequest) -> io::Result<()> {
        if let Some(running) = self.running.as_mut() {
            running.terminate()?;
            self.running = None;
        }

        self.start_request(request)
    }

    fn start_next(&mut self) -> io::Result<()> {
        let Some(request) = self.waiting.pop_front() else {
            return Ok(());
        };

        self.start_request(request)
    }

    fn start_request(&mut self, request: ScriptRequest) -> io::Result<()> {
        self.running = Some(RunningScript::start(request)?);

        Ok(())
    }
}
