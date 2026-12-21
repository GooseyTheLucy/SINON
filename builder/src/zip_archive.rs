// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;

use byteorder::{ByteOrder, LittleEndian};

use crate::error;
use crate::zip_records::{self, Entry};

const CENTRAL_SIGNATURE: u32 = 0x0201_4b50;
const END_SIGNATURE: u32 = 0x0605_4b50;

const CENTRAL_HEADER_SIZE: usize = 46;
const END_HEADER_SIZE: usize = 22;
const END_SEARCH_SIZE: usize = END_HEADER_SIZE + u16::MAX as usize;

pub(crate) struct Layout {
    pub(crate) central_offset: u32,
    pub(crate) central_size: u32,
    pub(crate) entry_count: u16,
}

impl Layout {
    fn with_appended(
        &self,
        local_bytes: usize,
        central_bytes: usize,
        entries: usize,
    ) -> io::Result<Self> {
        let central_offset = self.central_offset as u64 + local_bytes as u64;
        let central_size = self.central_size as u64 + central_bytes as u64;
        let entry_count = self.entry_count as u64 + entries as u64;

        Ok(Self {
            central_offset: classic_zip_value(central_offset)?,
            central_size: classic_zip_value(central_size)?,
            entry_count: classic_zip_value(entry_count)?,
        })
    }

    fn patch_end_record(&self, end_record: &mut [u8]) {
        LittleEndian::write_u16(&mut end_record[8..10], self.entry_count);
        LittleEndian::write_u16(&mut end_record[10..12], self.entry_count);
        LittleEndian::write_u32(&mut end_record[12..16], self.central_size);
        LittleEndian::write_u32(&mut end_record[16..20], self.central_offset);
    }
}

pub(crate) fn inspect(path: &Path) -> io::Result<Layout> {
    inspect_file(&mut File::open(path)?)
}

pub(crate) fn encrypted_manifest(system_archive: &Path) -> io::Result<Vec<u8>> {
    let mut archive = zip::ZipArchive::new(File::open(system_archive)?)?;
    let mut manifest = archive.by_name(".lge.upgrade.xml")?;
    let mut contents = Vec::new();

    manifest.read_to_end(&mut contents)?;

    Ok(contents)
}

pub(crate) fn append(path: &Path, entries: &[Entry<'_>]) -> io::Result<Layout> {
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;

    let original = inspect_file(&mut file)?;
    let records = zip_records::encode(entries, original.central_offset)?;
    let updated =
        original.with_appended(records.local.len(), records.central.len(), entries.len())?;

    let mut tail = Vec::new();

    file.seek(SeekFrom::Start(original.central_offset.into()))?;
    file.read_to_end(&mut tail)?;

    let (stock_central, end_record) = tail.split_at(original.central_size as usize);
    let mut end_record = end_record.to_owned();

    updated.patch_end_record(&mut end_record);

    file.seek(SeekFrom::Start(original.central_offset.into()))?;

    for section in [
        records.local.as_slice(),
        stock_central,
        records.central.as_slice(),
        end_record.as_slice(),
    ] {
        file.write_all(section)?;
    }

    let archive_size = file.stream_position()?;

    file.set_len(archive_size)?;
    file.sync_all()?;

    Ok(updated)
}

fn inspect_file(file: &mut File) -> io::Result<Layout> {
    let end = EndRecord::read(file)?;
    let mut central_directory = vec![0; end.central_size as usize];

    file.seek(SeekFrom::Start(end.central_offset.into()))?;
    file.read_exact(&mut central_directory)?;

    validate_central_directory(&central_directory, end.entry_count)?;

    Ok(Layout {
        central_offset: end.central_offset,
        central_size: end.central_size,
        entry_count: end.entry_count,
    })
}

struct EndRecord {
    central_offset: u32,
    central_size: u32,
    entry_count: u16,
}

impl EndRecord {
    fn read(file: &mut File) -> io::Result<Self> {
        let file_size = file.metadata()?.len();

        if file_size < END_HEADER_SIZE as u64 {
            return Err(invalid_archive("The file is too small to be a ZIP archive"));
        }

        let search_size = file_size.min(END_SEARCH_SIZE as u64) as usize;
        let search_start = file_size - search_size as u64;
        let mut tail = vec![0; search_size];

        file.seek(SeekFrom::Start(search_start))?;
        file.read_exact(&mut tail)?;

        let position = find_end_record(&tail)
            .ok_or_else(|| invalid_archive("The ZIP end record could not be found"))?;
        let record = &tail[position..];

        let disk = LittleEndian::read_u16(&record[4..]);
        let central_disk = LittleEndian::read_u16(&record[6..]);
        let disk_entries = LittleEndian::read_u16(&record[8..]);
        let entry_count = LittleEndian::read_u16(&record[10..]);
        let central_size = LittleEndian::read_u32(&record[12..]);
        let central_offset = LittleEndian::read_u32(&record[16..]);

        if disk != 0 || central_disk != 0 || disk_entries != entry_count {
            return Err(invalid_archive("Multi-disk ZIP archives are not supported"));
        }

        if entry_count == u16::MAX || central_size == u32::MAX || central_offset == u32::MAX {
            return Err(invalid_archive("ZIP64 archives are not supported"));
        }

        let end_offset = search_start + position as u64;

        if central_offset as u64 + central_size as u64 != end_offset {
            return Err(invalid_archive(
                "The ZIP central-directory geometry is inconsistent",
            ));
        }

        Ok(Self {
            central_offset,
            central_size,
            entry_count,
        })
    }
}

fn find_end_record(tail: &[u8]) -> Option<usize> {
    if tail.len() < END_HEADER_SIZE {
        return None;
    }

    for position in (0..=tail.len() - END_HEADER_SIZE).rev() {
        let record = &tail[position..];

        if LittleEndian::read_u32(record) != END_SIGNATURE {
            continue;
        }

        let comment_length = LittleEndian::read_u16(&record[20..]) as usize;

        if END_HEADER_SIZE + comment_length == record.len() {
            return Some(position);
        }
    }

    None
}

fn validate_central_directory(directory: &[u8], entry_count: u16) -> io::Result<()> {
    let mut remaining = directory;

    for _ in 0..entry_count {
        let record_size = central_record_size(remaining)?;
        remaining = &remaining[record_size..];
    }

    if !remaining.is_empty() {
        return Err(invalid_archive(
            "The ZIP central directory contains unrecognised trailing data",
        ));
    }

    Ok(())
}

fn central_record_size(record: &[u8]) -> io::Result<usize> {
    if record.len() < CENTRAL_HEADER_SIZE || LittleEndian::read_u32(record) != CENTRAL_SIGNATURE {
        return Err(invalid_archive(
            "The ZIP central directory contains an invalid record",
        ));
    }

    let name_length = LittleEndian::read_u16(&record[28..]) as usize;
    let extra_length = LittleEndian::read_u16(&record[30..]) as usize;
    let comment_length = LittleEndian::read_u16(&record[32..]) as usize;
    let size = CENTRAL_HEADER_SIZE + name_length + extra_length + comment_length;

    if size > record.len() {
        return Err(invalid_archive(
            "The ZIP central directory contains a truncated record",
        ));
    }

    Ok(size)
}

fn invalid_archive(message: impl Into<String>) -> io::Error {
    error::new(ErrorKind::InvalidData, message)
}

fn classic_limit() -> io::Error {
    invalid_archive("The modified archive exceeds the classic ZIP limits")
}

fn classic_zip_value<T>(value: u64) -> io::Result<T>
where
    T: TryFrom<u64>,
{
    T::try_from(value).map_err(|_| classic_limit())
}
