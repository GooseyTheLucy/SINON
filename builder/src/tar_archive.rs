// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::io;

use flate2::write::GzEncoder;
use flate2::{Compression, GzBuilder};
use tar::{Builder, EntryType, Header};

pub(crate) fn build(encrypted_manifest: &[u8]) -> io::Result<Vec<u8>> {
    let gzip = GzBuilder::new()
        .mtime(0)
        .write(Vec::new(), Compression::default());
    let mut archive = Builder::new(gzip);

    for name in ["whatsnew", "whatsnew_controls"] {
        append(&mut archive, name, EntryType::Directory, 0o755, None, &[])?;
    }

    append(
        &mut archive,
        ".lge.upgrade.xml",
        EntryType::Regular,
        0o644,
        None,
        encrypted_manifest,
    )?;

    for (name, target) in [
        ("sinon-root", ".//..//..//.."),
        ("sinon-root/update/usb/temp/sinon-tmp", "/tmp"),
        ("sinon-root/update/usb/temp/sinon-fs", "/proc/sys/fs"),
        (
            "sinon-root/update/usb/temp/sinon-kernel",
            "/proc/sys/kernel",
        ),
    ] {
        append(
            &mut archive,
            name,
            EntryType::Symlink,
            0o777,
            Some(target),
            &[],
        )?;
    }

    archive.into_inner()?.finish()
}

fn append(
    archive: &mut Builder<GzEncoder<Vec<u8>>>,
    name: &str,
    kind: EntryType,
    mode: u32,
    target: Option<&str>,
    contents: &[u8],
) -> io::Result<()> {
    let mut header = Header::new_gnu();
    header.set_path(name)?;
    header.set_entry_type(kind);
    header.set_mode(mode);
    header.set_uid(0);
    header.set_gid(0);
    header.set_mtime(0);
    header.set_size(contents.len() as u64);

    if let Some(target) = target {
        header.set_link_name_literal(target.as_bytes())?;
    }

    header.set_cksum();

    archive.append(&header, contents)
}
