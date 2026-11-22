// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

mod instance;
mod media_detection;
mod script_runner;

use std::fs::OpenOptions;
use std::io;
use std::io::ErrorKind;
use std::thread;
use std::time::{Duration, Instant};

use instance::AcquiredOutcome;
use media_detection::{MediaDetector, MediaEvent};
use script_runner::ScriptRunner;

const SCAN_INTERVAL: Duration = Duration::from_millis(500);
const RECOVERY_WINDOW: Duration = Duration::from_secs(30);
const RECOVERY_MARKER: &str = "/var/volatile/.sinon-recovery-checked";

fn open_recovery_window() -> io::Result<Option<Instant>> {
    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(RECOVERY_MARKER)
    {
        Ok(_) => Ok(Some(Instant::now() + RECOVERY_WINDOW)),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(None),
        Err(error) => Err(error),
    }
}

fn recovery_is_allowed(deadline: Option<Instant>) -> bool {
    deadline.is_some_and(|deadline| Instant::now() < deadline)
}

fn process_media_changes(
    media: &mut MediaDetector,
    scripts: &mut ScriptRunner,
    recovery_allowed: bool,
) -> io::Result<()> {
    for event in media.scan()? {
        match event {
            MediaEvent::Mounted(mount_point) => {
                scripts.mounted(&mount_point, recovery_allowed)?;
            }
            MediaEvent::Unmounted(mount_point) => {
                scripts.unmounted(&mount_point);
            }
        }
    }

    Ok(())
}

fn main() -> io::Result<()> {
    println!("SINON version {}", env!("CARGO_PKG_VERSION"));

    let _instance = match instance::acquire()? {
        AcquiredOutcome::Acquired(instance) => instance,
        AcquiredOutcome::AlreadyRunning => return Ok(()),
    };

    let recovery_deadline = open_recovery_window()?;
    let mut media = MediaDetector::new();
    let mut scripts = ScriptRunner::new();

    loop {
        process_media_changes(
            &mut media,
            &mut scripts,
            recovery_is_allowed(recovery_deadline),
        )?;

        scripts.poll()?;
        thread::sleep(SCAN_INTERVAL);
    }
}
