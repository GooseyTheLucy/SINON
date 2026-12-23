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
const SYNC: &str = "/bin/sync";

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

fn main() -> Result<()> {
    if !system_popup::confirm_uninstall()? {
        return Ok(());
    }

    let _spinner_connection = system_popup::show_progress()?;
    uninstall()?;
    sync_fs()?;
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

fn sync_fs() -> io::Result<()> {
    let status = Command::new(SYNC).status()?;

    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "sync exited with {status} while flushing filesystem writes"
        )))
    }
}

fn reboot() -> Result<()> {
    zbus::block_on(async {
        let connection = zbus::Connection::system().await?;
        let proxy = zbus::Proxy::new(
            &connection,
            "com.lge.car.micom",
            "/Ihu",
            "com.lge.car.micom.ihu",
        )
        .await?;

        let payload = vec![0_u8, 0_u8];

        proxy
            .call_method("SetHWPeripheralReset", &(payload))
            .await?;

        Ok(())
    })
}
