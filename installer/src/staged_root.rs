// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use procfs::process::all_processes;

const STAGED_ROOT: &str = "/rw_data/mnt/root";
const UPDATE_SCRIPT: &str = "etc/update_start_5w.sh";
const INSTALLATION_PREREQUISITES: [&str; 3] = [
    "etc/smack_setup.sh",
    "lib/systemd/system/smack-setup.service",
    "etc/systemd/system/multi-user.target.wants",
];
const POLL_INTERVAL: Duration = Duration::from_secs(1);
const WAIT_LIMIT: Duration = Duration::from_hours(2);

pub(crate) fn wait() -> io::Result<PathBuf> {
    let deadline = Instant::now() + WAIT_LIMIT;
    let update_script = Path::new(STAGED_ROOT).join(UPDATE_SCRIPT);

    while Instant::now() < deadline {
        if installation_window_is_open(&update_script)? {
            return Ok(PathBuf::from(STAGED_ROOT));
        }

        thread::sleep(POLL_INTERVAL);
    }

    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "The staged update root did not become ready within the time limit",
    ))
}

fn installation_window_is_open(update_script: &Path) -> io::Result<bool> {
    Ok(installation_prerequisites_exist() && update_process_is_running(update_script)?)
}

fn installation_prerequisites_exist() -> bool {
    let root = Path::new(STAGED_ROOT);

    INSTALLATION_PREREQUISITES
        .iter()
        .all(|path| root.join(path).exists())
}

fn update_process_is_running(update_script: &Path) -> io::Result<bool> {
    let update_script = update_script.to_string_lossy();
    let processes = all_processes().map_err(io::Error::other)?;

    for process in processes.flatten() {
        let Ok(command) = process.cmdline() else {
            continue;
        };

        if is_update_command(&command, update_script.as_ref()) {
            return Ok(true);
        }
    }

    Ok(false)
}

fn is_update_command(command: &[String], update_script: &str) -> bool {
    let [.., script, root, source, target] = command else {
        return false;
    };

    (
        script.as_str(),
        root.as_str(),
        source.as_str(),
        target.as_str(),
    ) == (update_script, STAGED_ROOT, "usb", "rootfs")
}
