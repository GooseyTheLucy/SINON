// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use procfs::process::all_processes;

const STAGED_ROOT: &str = "/rw_data/mnt/root";
const UPDATE_SCRIPT: &str = "etc/update_start_5w.sh";
const INSTALLATION_PREREQUISITES: [&str; 2] = [
    "etc/smack_setup.sh",
    "lib/systemd/system/smack-setup.service",
];
const POLL_INTERVAL: Duration = Duration::from_millis(200);
const WAIT_LIMIT: Duration = Duration::from_hours(2);

pub(crate) fn wait() -> io::Result<PathBuf> {
    let deadline = Instant::now() + WAIT_LIMIT;
    let update_script = Path::new(STAGED_ROOT).join(UPDATE_SCRIPT);
    let mut observed_rootfs_writer = false;

    while Instant::now() < deadline {
        let rootfs_writer_running = rootfs_writer_is_running()?;
        observed_rootfs_writer |= rootfs_writer_running;

        if installation_window_is_open(
            &update_script,
            observed_rootfs_writer,
            rootfs_writer_running,
        )? {
            return Ok(PathBuf::from(STAGED_ROOT));
        }

        thread::sleep(POLL_INTERVAL);
    }

    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "The staged update root did not become ready within the time limit",
    ))
}

fn installation_window_is_open(
    update_script: &Path,
    observed_rootfs_writer: bool,
    rootfs_writer_running: bool,
) -> io::Result<bool> {
    if !installation_prerequisites_exist() || rootfs_writer_running {
        return Ok(false);
    }

    Ok(observed_rootfs_writer || update_process_is_running(update_script)?)
}

fn installation_prerequisites_exist() -> bool {
    let root = Path::new(STAGED_ROOT);

    INSTALLATION_PREREQUISITES
        .iter()
        .all(|path| root.join(path).exists())
}

fn update_process_is_running(update_script: &Path) -> io::Result<bool> {
    let update_script = update_script.to_string_lossy();
    process_matches(|command| is_update_command(command, update_script.as_ref()))
}

fn rootfs_writer_is_running() -> io::Result<bool> {
    process_matches(is_rootfs_writer_command)
}

fn process_matches(predicate: impl Fn(&[String]) -> bool) -> io::Result<bool> {
    let processes = all_processes().map_err(io::Error::other)?;

    for process in processes.flatten() {
        let Ok(command) = process.cmdline() else {
            continue;
        };

        if predicate(&command) {
            return Ok(true);
        }
    }

    Ok(false)
}

fn is_update_command(command: &[String], update_script: &str) -> bool {
    let expected = format!("{update_script} {STAGED_ROOT} usb rootfs");

    command.join(" ").contains(&expected)
}

fn is_rootfs_writer_command(command: &[String]) -> bool {
    let mut has_tar = false;
    let mut has_extract_mode = false;
    let mut targets_staged_root = false;
    let mut previous = None;

    for word in command
        .iter()
        .flat_map(|argument| argument.split_ascii_whitespace())
    {
        has_tar |= word == "tar" || word.ends_with("/tar");
        has_extract_mode |= word == "-xvm";
        targets_staged_root |= previous == Some("-C") && word == STAGED_ROOT;
        previous = Some(word);
    }

    has_tar && has_extract_mode && targets_staged_root
}
