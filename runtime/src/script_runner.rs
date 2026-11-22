// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::collections::VecDeque;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;

use nix::errno::Errno;
use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;

const PAYLOAD_SCRIPT: &str = "payload.sh";
const RECOVERY_SCRIPT: &str = "recover.sh";
const FORCE_MARKER: &str = ".force-payload";
const TERMINATION_GRACE: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ScriptKind {
    Payload,
    Recovery,
}

#[derive(Debug, Eq, PartialEq)]
struct ScriptRequest {
    kind: ScriptKind,
    mount_point: PathBuf,
    script_path: PathBuf,
    force: bool,
}

struct RunningScript {
    #[expect(dead_code, reason = "preparing for upcoming infolog feature")]
    request: ScriptRequest,
    child: Child,
    process_group: Pid,
}

pub(crate) struct ScriptRunner {
    running: Option<RunningScript>,
    waiting: VecDeque<ScriptRequest>,
}

impl ScriptKind {
    fn filename(self) -> &'static str {
        match self {
            Self::Payload => PAYLOAD_SCRIPT,
            Self::Recovery => RECOVERY_SCRIPT,
        }
    }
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

        Ok(Self {
            request,
            child,
            process_group,
        })
    }

    fn finished(&mut self) -> io::Result<bool> {
        Ok(self.child.try_wait()?.is_some())
    }

    fn terminate(&mut self) -> io::Result<()> {
        if self.finished()? {
            return Ok(());
        }

        if !self.signal_group(Signal::SIGTERM)? {
            self.child.wait()?;
            return Ok(());
        }

        thread::sleep(TERMINATION_GRACE);
        self.signal_group(Signal::SIGKILL)?;
        self.child.wait()?;

        Ok(())
    }

    fn signal_group(&self, signal: Signal) -> io::Result<bool> {
        match killpg(self.process_group, signal) {
            Ok(()) => Ok(true),
            Err(Errno::ESRCH) => Ok(false),
            Err(error) => Err(io::Error::from_raw_os_error(error as i32)),
        }
    }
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
            if !running.finished()? {
                return Ok(());
            }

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
