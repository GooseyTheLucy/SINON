// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use crc32fast::Hasher;

use crate::error;

pub(crate) fn update(manifest: &Path, archive: &Path) -> io::Result<()> {
    let archive_name = archive
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or_else(|| invalid_manifest("The SYSTEM archive has no valid filename"))?;

    let archive_size = fs::metadata(archive)?.len();

    let archive_crc = crc32(archive)? as i32;

    let source = fs::read_to_string(manifest)?;
    let updated = update_system_row(&source, archive_name, archive_crc, archive_size)?;

    fs::write(manifest, updated)
}

fn update_system_row(
    manifest: &str,
    archive_name: &str,
    archive_crc: i32,
    archive_size: u64,
) -> io::Result<String> {
    let mut output = String::with_capacity(manifest.len());
    let mut found = false;

    for line in manifest.split_inclusive('\n') {
        if row_filename(line) != Some(archive_name) {
            output.push_str(line);
            continue;
        }

        if found {
            return Err(invalid_manifest(
                "The version manifest contains multiple SYSTEM archive rows",
            ));
        }

        output.push_str(&rewrite_row(line, archive_crc, archive_size)?);

        found = true;
    }

    if !found {
        return Err(invalid_manifest(
            "The version manifest does not contain the SYSTEM archive",
        ));
    }

    Ok(output)
}

fn row_filename(row: &str) -> Option<&str> {
    row.split('|').nth(1)
}

fn rewrite_row(row: &str, archive_crc: i32, archive_size: u64) -> io::Result<String> {
    let (contents, line_ending) = split_line_ending(row);
    let fields: Vec<_> = contents.splitn(6, '|').collect();

    let [location, filename, identifier, _, _, remainder] = fields.as_slice() else {
        return Err(invalid_manifest("The SYSTEM archive row is malformed"));
    };

    Ok(format!(
        "{location}|{filename}|{identifier}|\
         {archive_crc}|{archive_size}|\
         {remainder}{line_ending}"
    ))
}

fn split_line_ending(line: &str) -> (&str, &str) {
    if let Some(contents) = line.strip_suffix("\r\n") {
        (contents, "\r\n")
    } else if let Some(contents) = line.strip_suffix('\n') {
        (contents, "\n")
    } else {
        (line, "")
    }
}

fn crc32(path: &Path) -> io::Result<u32> {
    let mut file = File::open(path)?;
    let mut checksum = Crc32Writer {
        hasher: Hasher::new(),
    };

    io::copy(&mut file, &mut checksum)?;

    Ok(checksum.hasher.finalize())
}

struct Crc32Writer {
    hasher: Hasher,
}

impl Write for Crc32Writer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.hasher.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn invalid_manifest(message: impl Into<String>) -> io::Error {
    error::new(ErrorKind::InvalidData, message)
}
