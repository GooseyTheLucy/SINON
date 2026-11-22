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

struct InfologState(Cow<'static, str>);

impl InfologState {
    const RUNNING: Self = Self(Cow::Borrowed("Running."));
    const SUCCEEDED: Self = Self(Cow::Borrowed("Finished successfully.\nExit code: 0"));
    const UNKNOWN: Self = Self(Cow::Borrowed("Finished with an unknown result."));
    const REPLACED: Self = Self(Cow::Borrowed("Stopped to run a force run payload."));

    fn failed(summary: &'static str, error: io::Error) -> Self {
        Self(format!("{summary}\nError: {error}").into())
    }

    fn message(self) -> Cow<'static, str> {
        self.0
    }
}

impl From<ExitStatus> for InfologState {
    fn from(status: ExitStatus) -> Self {
        match status.code() {
            Some(0) => Self::SUCCEEDED,
            Some(code) => Self(format!("Finished with an error.\nExit code: {code}").into()),
            None => status.signal().map_or(Self::UNKNOWN, |signal| {
                Self(format!("Terminated by signal {signal}.").into())
            }),
        }
    }
}

struct Infolog {
    file: Option<File>,
    script: ScriptKind,
}

impl Infolog {
    fn new(request: &ScriptRequest) -> Self {
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(request.mount_point.join(INFOLOG_FILENAME))
            .ok();

        Self {
            file,
            script: request.kind,
        }
    }

    fn update(&mut self, state: InfologState) {
        let Some(file) = self.file.as_mut() else {
            return;
        };

        if Self::write(file, self.script, state).is_err() {
            self.file = None;
        }
    }

    fn write(file: &mut File, script: ScriptKind, state: InfologState) -> io::Result<()> {
        let contents = format!(
            "SINON {}\n{}\n\n{}\n",
            env!("CARGO_PKG_VERSION"),
            script.filename(),
            state.message(),
        );

        file.set_len(0)?;
        file.rewind()?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()
    }
}

fn attempt_with_infolog<T>(
    request: &ScriptRequest,
    operation: impl FnOnce() -> io::Result<T>,
    failure_message: &'static str,
) -> Option<(T, Infolog)> {
    let mut infolog = Infolog::new(request);

    match operation() {
        Ok(result) => Some((result, infolog)),
        Err(error) => {
            infolog.update(InfologState::failed(failure_message, error));
            None
        }
    }
}

fn spawn_script(request: &ScriptRequest) -> io::Result<Child> {
    let mut command = Command::new("/bin/sh");

    command.arg(&request.script_path);
    command.current_dir(&request.mount_point);
    command.stdin(Stdio::null());
    command.stdout(Stdio::null());
    command.stderr(Stdio::null());
    command.process_group(0);

    command.spawn()
}

struct RunningScript {
    infolog: Infolog,
    child: Child,
    process_group: Pid,
}

enum StopOutcome {
    Exited(ExitStatus),
    Replaced,
}

impl RunningScript {
    fn start(request: ScriptRequest) -> Option<Self> {
        let (child, infolog) = attempt_with_infolog(
            &request,
            || spawn_script(&request),
            "Could not start the script.",
        )?;

        let process_group = Pid::from_raw(child.id() as i32);
        let mut running = Self {
            infolog,
            child,
            process_group,
        };

        running.infolog.update(InfologState::RUNNING);

        Some(running)
    }

    fn exit_status(&mut self) -> io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    fn terminate(&mut self) -> io::Result<()> {
        let state = match self.stop_process()? {
            StopOutcome::Exited(status) => status.into(),
            StopOutcome::Replaced => InfologState::REPLACED,
        };

        self.infolog.update(state);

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

    pub(crate) fn mounted(&mut self, mount_point: &Path, recovery_allowed: bool) {
        let Some(request) = discover_script(mount_point, recovery_allowed) else {
            return;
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

    pub(crate) fn poll(&mut self) {
        if let Some(running) = self.running.as_mut() {
            match running.exit_status() {
                Ok(Some(status)) => {
                    running.infolog.update(status.into());
                    self.running = None;
                }
                Ok(None) | Err(_) => return,
            }
        }

        self.start_when_idle()
    }

    fn submit(&mut self, request: ScriptRequest) {
        self.waiting.push_back(request);
        self.start_when_idle()
    }

    fn replace_running(&mut self, request: ScriptRequest) {
        if let Some(running) = self.running.as_mut() {
            let stopped = attempt_with_infolog(
                &request,
                || running.terminate(),
                "Could not stop the running script.",
            );

            if stopped.is_none() {
                return;
            }

            self.running = None;
        }

        self.waiting.push_front(request);
        self.start_when_idle()
    }

    fn start_when_idle(&mut self) {
        if self.running.is_some() {
            return;
        }

        if let Some(request) = self.waiting.pop_front() {
            self.running = RunningScript::start(request);
        }
    }
}
