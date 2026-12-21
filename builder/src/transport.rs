// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::io::{self, Write};
use std::path::Path;

use flate2::Compression;
use flate2::write::DeflateEncoder;

use crate::zip_archive::{self, Layout};
use crate::zip_records::Entry;

const WHATSNEW_MEMBER: &str = ".whatsnew.tar.gz";
const STAGE1_MEMBER: &str = "usb/temp/sinon-tmp/sinon-stage1.sh";
const INSTALLER_MEMBER: &str = "usb/temp/sinon-tmp/sinon-installer";
const RUNTIME_MEMBER: &str = "usb/temp/sinon-tmp/sinon-runtime";
const SUID_MEMBER: &str = "usb/temp/sinon-fs/suid_dumpable";
const CORE_PATTERN_MEMBER: &str = "usb/temp/sinon-kernel/core_pattern";
const CRASH_PRIMER_MEMBER: &str = "gen5wl-busybox-crash-primer";

const SUID_CONTENTS: &[u8] = b"2\n";
const CORE_PATTERN_CONTENTS: &[u8] = b"|/bin/sh /tmp/sinon-stage1.sh core-pattern\n";
const CRASH_PRIMER_CONTENTS: &[u8; 4096] = &[b'P'; 4096];

const REGRESSION_MEMBER: &str = "gen5wl-busybox-regression";
const REGRESSION_CRC32: u32 = 0x39;
const REGRESSION_UNCOMPRESSED_SIZE: u32 = 60;
const REGRESSION_PAYLOAD: &[u8; 55] = include_bytes!("../assets/busybox-regression.bin");

const ANCHOR_MEMBER: &str = "sinon-admission-anchor";
const ANCHOR_CONTENTS: &[u8] = b"SINON indexed admission anchor\n";

pub(crate) struct Artifacts<'a> {
    pub(crate) stage1: &'a [u8],
    pub(crate) installer: &'a [u8],
    pub(crate) runtime: &'a [u8],
}

pub(crate) fn apply(
    system_archive: &Path,
    artifacts: Artifacts<'_>,
    whatsnew_tar_gz: &[u8],
) -> io::Result<Layout> {
    let whatsnew_size = u32::try_from(whatsnew_tar_gz.len()).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "The WhatsNew archive is too large",
        )
    })?;

    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(whatsnew_tar_gz)?;
    let compressed_whatsnew = encoder.finish()?;

    let entries = [
        Entry::deflated(
            WHATSNEW_MEMBER,
            &compressed_whatsnew,
            crc32fast::hash(whatsnew_tar_gz),
            whatsnew_size,
        ),
        Entry::stored(STAGE1_MEMBER, artifacts.stage1),
        Entry::stored(INSTALLER_MEMBER, artifacts.installer),
        Entry::stored(RUNTIME_MEMBER, artifacts.runtime),
        Entry::stored(SUID_MEMBER, SUID_CONTENTS),
        Entry::stored(CORE_PATTERN_MEMBER, CORE_PATTERN_CONTENTS),
        Entry::stored(CRASH_PRIMER_MEMBER, CRASH_PRIMER_CONTENTS),
        Entry::regression(
            REGRESSION_MEMBER,
            REGRESSION_PAYLOAD,
            REGRESSION_CRC32,
            REGRESSION_UNCOMPRESSED_SIZE,
        ),
        Entry::stored(ANCHOR_MEMBER, ANCHOR_CONTENTS),
    ];

    zip_archive::append(system_archive, &entries)
}
