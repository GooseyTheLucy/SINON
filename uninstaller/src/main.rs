// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

mod rootfs;
mod settings_confirmation;
mod smack_override;
mod system_popup;
mod uninstallation;

use std::error::Error;
use std::io;
use std::path::Path;
use std::process::Command;

const ROOT: &str = "/";
const SYSTEMCTL: &str = "/bin/systemctl";

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

fn main() -> Result<()> {
    if !system_popup::confirm_uninstall()? {
        return Ok(());
    }

    let _spinner_connection = system_popup::show_progress()?;
    uninstall()?;
    reboot()
}

fn uninstall() -> Result<()> {
    let root = Path::new(ROOT);
    let writable_root = rootfs::WritableRoot::acquire()?;

    settings_confirmation::remove(root)?;
    smack_override::remove(root)?;
    uninstallation::remove(root)?;

    writable_root.restore()?;

    Ok(())
}

fn reboot() -> Result<()> {
    let status = Command::new(SYSTEMCTL).arg("reboot").status()?;

    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("systemctl exited with {status} while rebooting")).into())
    }
}
