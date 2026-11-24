// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::fs::{self, File};
use std::io::{self, Write};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;

const RUNTIME_SOURCE: &str = "/tmp/sinon-runtime";
const RUNTIME_DIRECTORY: &str = "app/share/sinon";
const RUNTIME_TARGET: &str = "app/share/sinon/sinon";
const SERVICE_TARGET: &str = "etc/systemd/system/sinon.service";
const SERVICE_LINK: &str = "etc/systemd/system/multi-user.target.wants/sinon.service";
const SERVICE_LINK_TARGET: &str = "../sinon.service";
const SERVICE: &[u8] = include_bytes!("../sinon.service");

pub(crate) fn install(root: &Path) -> io::Result<()> {
    let runtime = fs::read(RUNTIME_SOURCE)?;

    if !runtime.starts_with(b"\x7fELF") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "The extracted runtime is not an ELF executable",
        ));
    }

    let runtime_directory = root.join(RUNTIME_DIRECTORY);
    let runtime_target = root.join(RUNTIME_TARGET);
    let service_target = root.join(SERVICE_TARGET);
    let service_link = root.join(SERVICE_LINK);

    for target in [&runtime_target, &service_target, &service_link] {
        ensure_absent(target)?;
    }

    install_file(&runtime_target, &runtime, 0o755)?;

    fs::set_permissions(&runtime_directory, fs::Permissions::from_mode(0o755))?;
    sync_directory(&runtime_directory)?;

    install_file(&service_target, SERVICE, 0o644)
}

pub(crate) fn enable_runtime_service(root: &Path) -> io::Result<()> {
    enable_service(&root.join(SERVICE_LINK))
}

fn ensure_absent(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Ok(_) => Err(path_conflict(path)),
        Err(error) => Err(error),
    }
}

fn install_file(target: &Path, contents: &[u8], mode: u32) -> io::Result<()> {
    with_parent_directory(target, |parent| {
        let temporary = parent.join(".sinon-installing");

        write_temporary_file(&temporary, contents, mode)?;
        fs::rename(temporary, target)
    })
}

fn write_temporary_file(path: &Path, contents: &[u8], mode: u32) -> io::Result<()> {
    let mut file = File::create(path)?;

    file.write_all(contents)?;
    file.set_permissions(fs::Permissions::from_mode(mode))?;
    file.sync_all()
}

fn enable_service(link: &Path) -> io::Result<()> {
    with_parent_directory(link, |_| symlink(SERVICE_LINK_TARGET, link))
}

fn with_parent_directory(
    target: &Path,
    operation: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let parent = parent_directory(target)?;

    fs::create_dir_all(parent)?;
    operation(parent)?;
    sync_directory(parent)
}

fn parent_directory(path: &Path) -> io::Result<&Path> {
    path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "Cannot install {} because it has no parent directory",
                path.display()
            ),
        )
    })
}

fn sync_directory(path: &Path) -> io::Result<()> {
    File::open(path)?.sync_all()
}

fn path_conflict(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!("Refusing to replace {}", path.display()),
    )
}
