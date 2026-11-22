// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::borrow::Cow;
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{self, Seek, Write};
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

impl InfologState {
    fn message(self) -> Cow<'static, str> {
        match self {
            Self::Running => "Running.".into(),
            Self::Succeeded => "Finished successfully.\nExit code: 0".into(),
            Self::Failed(code) => format!("Finished with an error.\nExit code: {code}").into(),
            Self::Terminated(signal) => format!("Terminated by signal {signal}.").into(),
            Self::Unknown => "Finished with an unknown result.".into(),
            Self::Replaced => "Stopped to run a force run payload.".into(),
        }
    }
}

struct Infolog {
    file: File,
    script: ScriptKind,
}

impl Infolog {
    fn open(request: &ScriptRequest) -> io::Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(request.mount_point.join(INFOLOG_FILENAME))?;

        Ok(Self {
            file,
            script: request.kind,
        })
    }

    fn update(&mut self, state: InfologState) -> io::Result<()> {
        let contents = format!(
            "SINON {}\n{}\n\n{}\n",
            env!("CARGO_PKG_VERSION"),
            self.script.filename(),
            state.message(),
        );

        self.file.set_len(0)?;
        self.file.rewind()?;
        self.file.write_all(contents.as_bytes())?;
        self.file.sync_all()
    }
}

struct RunningScript {
    infolog: Option<Infolog>,
    child: Child,
    process_group: Pid,
}

enum StopOutcome {
    Exited(ExitStatus),
    Replaced,
}

impl RunningScript {
    fn start(request: ScriptRequest) -> io::Result<Self> {
        let infolog = Infolog::open(&request).ok();

        let child = Command::new("/bin/sh")
            .arg(&request.script_path)
            .current_dir(&request.mount_point)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()?;

        let process_group = Pid::from_raw(child.id() as i32);
        let mut running = Self {
            infolog,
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
        let state = match self.stop_process()? {
            StopOutcome::Exited(status) => status.into(),
            StopOutcome::Replaced => InfologState::Replaced,
        };

        self.update_infolog(state);

        Ok(())
    }

    fn stop_process(&mut self) -> io::Result<StopOutcome> {
        if let Some(status) = self.exit_status()? {
            return Ok(StopOutcome::Exited(status));
        }

        if !self.signal_group(Signal::SIGTERM)? {
            return Ok(StopOutcome::Exited(self.child.wait()?));
        }

        thread::sleep(TERMINATION_GRACE);
        self.signal_group(Signal::SIGKILL)?;
        self.child.wait()?;

        Ok(StopOutcome::Replaced)
    }

    fn update_infolog(&mut self, state: InfologState) {
        if let Some(infolog) = self.infolog.as_mut() {
            let _ = infolog.update(state);
        }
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

        self.start_when_idle()
    }

    fn submit(&mut self, request: ScriptRequest) -> io::Result<()> {
        self.waiting.push_back(request);
        self.start_when_idle()
    }

    fn replace_running(&mut self, request: ScriptRequest) -> io::Result<()> {
        if let Some(running) = self.running.as_mut() {
            running.terminate()?;
            self.running = None;
        }

        self.waiting.push_front(request);
        self.start_when_idle()
    }

    fn start_when_idle(&mut self) -> io::Result<()> {
        if self.running.is_some() {
            return Ok(());
        }

        if let Some(request) = self.waiting.pop_front() {
            self.running = Some(RunningScript::start(request)?);
        }

        Ok(())
    }
}
