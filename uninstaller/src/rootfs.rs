// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::io;
use std::process::Command;

use procfs::mounts;

const MOUNT: &str = "/bin/mount";

#[derive(Clone, Copy, Eq, PartialEq)]
enum AccessMode {
    ReadOnly,
    ReadWrite,
}

impl AccessMode {
    fn remount_option(self) -> &'static str {
        match self {
            Self::ReadOnly => "remount,ro",
            Self::ReadWrite => "remount,rw",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::ReadOnly => "read-only",
            Self::ReadWrite => "writable",
        }
    }
}

pub(crate) struct WritableRoot {
    restore_mode: Option<AccessMode>,
}

impl WritableRoot {
    pub(crate) fn acquire() -> io::Result<Self> {
        let restore_mode = (root_mode()? == AccessMode::ReadOnly).then_some(AccessMode::ReadOnly);

        let root = Self { restore_mode };

        if root.restore_mode.is_some() {
            set_mode(AccessMode::ReadWrite)?;
        }

        Ok(root)
    }

    pub(crate) fn restore(mut self) -> io::Result<()> {
        let Some(mode) = self.restore_mode else {
            return Ok(());
        };

        set_mode(mode)?;
        self.restore_mode = None;

        Ok(())
    }
}

impl Drop for WritableRoot {
    fn drop(&mut self) {
        if let Some(mode) = self.restore_mode {
            let _ = set_mode(mode);
        }
    }
}

fn root_mode() -> io::Result<AccessMode> {
    let root = mounts()
        .map_err(io::Error::other)?
        .into_iter()
        .find(|mount| mount.fs_file == "/")
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "The root filesystem was not found in the mount table",
            )
        })?;

    if root.fs_mntops.contains_key("ro") {
        Ok(AccessMode::ReadOnly)
    } else {
        Ok(AccessMode::ReadWrite)
    }
}

fn set_mode(mode: AccessMode) -> io::Result<()> {
    let status = Command::new(MOUNT)
        .args(["-o", mode.remount_option(), "/"])
        .status()?;

    if !status.success() {
        return Err(io::Error::other(format!(
            "Mount exited with {status} while making the root filesystem {}",
            mode.description()
        )));
    }

    if root_mode()? != mode {
        return Err(io::Error::other(format!(
            "The root filesystem did not become {}",
            mode.description()
        )));
    }

    Ok(())
}
