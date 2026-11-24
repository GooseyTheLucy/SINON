// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io;
use std::path::Path;

const RUNTIME_DIRECTORY: &str = "app/share/sinon";
const RUNTIME_TARGET: &str = "app/share/sinon/sinon";
const SERVICE_TARGET: &str = "etc/systemd/system/sinon.service";
const SERVICE_LINK: &str = "etc/systemd/system/multi-user.target.wants/sinon.service";
const SERVICE_LINK_TARGET: &str = "../sinon.service";
const SERVICE: &[u8] = include_bytes!("../../installer/sinon.service");

pub(crate) fn remove(root: &Path) -> io::Result<()> {
    let runtime_directory = root.join(RUNTIME_DIRECTORY);
    let runtime_target = root.join(RUNTIME_TARGET);
    let service_target = root.join(SERVICE_TARGET);
    let service_link = root.join(SERVICE_LINK);

    validate_runtime_directory(&runtime_directory)?;
    validate_file(&runtime_target)?;
    validate_service(&service_target)?;
    validate_service_link(&service_link)?;

    remove_file(&service_link)?;
    remove_file(&service_target)?;
    remove_file(&runtime_target)?;
    remove_directory(&runtime_directory)
}

fn validate_runtime_directory(path: &Path) -> io::Result<()> {
    let mut entries = fs::read_dir(path)?;
    let runtime = entries
        .next()
        .transpose()?
        .ok_or_else(|| invalid_installation("The SINON runtime directory is empty"))?;

    if runtime.file_name() != OsStr::new("sinon") || entries.next().is_some() {
        return Err(invalid_installation(
            "The SINON runtime directory contains unexpected files",
        ));
    }

    Ok(())
}

fn validate_file(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_file() {
        Ok(())
    } else {
        Err(invalid_installation(format!(
            "{} is not a regular file",
            path.display()
        )))
    }
}

fn validate_service(path: &Path) -> io::Result<()> {
    validate_file(path)?;

    if fs::read(path)? == SERVICE {
        Ok(())
    } else {
        Err(invalid_installation(
            "The installed SINON service does not match this release",
        ))
    }
}

fn validate_service_link(path: &Path) -> io::Result<()> {
    if fs::read_link(path)? == Path::new(SERVICE_LINK_TARGET) {
        Ok(())
    } else {
        Err(invalid_installation(
            "The SINON service link has an unexpected target",
        ))
    }
}

fn remove_file(path: &Path) -> io::Result<()> {
    fs::remove_file(path)?;
    sync_parent(path)
}

fn remove_directory(path: &Path) -> io::Result<()> {
    fs::remove_dir(path)?;
    sync_parent(path)
}

fn sync_parent(path: &Path) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{} has no parent directory", path.display()),
        )
    })?;

    File::open(parent)?.sync_all()
}

fn invalid_installation(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
