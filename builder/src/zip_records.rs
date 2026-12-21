// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::io::{self, Cursor, ErrorKind, Write};

use binrw::BinWrite;

use crate::error;

const VERSION_NEEDED: u16 = 20;
const LOCAL_HEADER_SIZE: usize = 30;
const CENTRAL_HEADER_SIZE: usize = 46;

const STORED_FORMAT: EntryFormat = EntryFormat {
    flags: 0,
    compression_method: 0,
    version_made_by: 0x0314,
    modified_date: ((2026 - 1980) << 9) | (1 << 5) | 1,
    external_attributes: 0o100644 << 16,
};

const REGRESSION_FORMAT: EntryFormat = EntryFormat {
    flags: 0x0800,
    compression_method: 8,
    version_made_by: 0x031e,
    modified_date: 0,
    external_attributes: 0,
};

pub(crate) struct Entry<'a> {
    name: &'a str,
    contents: &'a [u8],
    crc32: u32,
    uncompressed_size: Option<u32>,
    format: EntryFormat,
}

impl<'a> Entry<'a> {
    pub(crate) fn stored(name: &'a str, contents: &'a [u8]) -> Self {
        Self {
            name,
            contents,
            crc32: crc32fast::hash(contents),
            uncompressed_size: None,
            format: STORED_FORMAT,
        }
    }

    pub(crate) fn deflated(
        name: &'a str,
        compressed: &'a [u8],
        crc32: u32,
        uncompressed_size: u32,
    ) -> Self {
        Self {
            name,
            contents: compressed,
            crc32,
            uncompressed_size: Some(uncompressed_size),
            format: EntryFormat {
                compression_method: 8,
                ..STORED_FORMAT
            },
        }
    }

    pub(crate) fn regression(
        name: &'a str,
        payload: &'a [u8],
        crc32: u32,
        uncompressed_size: u32,
    ) -> Self {
        Self {
            name,
            contents: payload,
            crc32,
            uncompressed_size: Some(uncompressed_size),
            format: REGRESSION_FORMAT,
        }
    }

    fn encode(&self, local_offset: u32) -> io::Result<Record> {
        let name = self.name.as_bytes();
        let (local_header, central_header) =
            record_headers(self.common_header()?, self.format, local_offset);

        let local = encode_record(
            local_header,
            LOCAL_HEADER_SIZE + name.len() + self.contents.len(),
            &[name, self.contents],
        )?;
        let central = encode_record(central_header, CENTRAL_HEADER_SIZE + name.len(), &[name])?;

        Ok(Record { local, central })
    }

    fn common_header(&self) -> io::Result<CommonHeader> {
        let name_length = u16::try_from(self.name.len())
            .map_err(|_| invalid_record("A ZIP member name is too long"))?;
        let compressed_size = zip_size(self.contents.len(), "A ZIP member is too large")?;

        Ok(CommonHeader {
            flags: self.format.flags,
            compression_method: self.format.compression_method,
            modified_time: 0,
            modified_date: self.format.modified_date,
            crc32: self.crc32,
            compressed_size,
            uncompressed_size: self.uncompressed_size.unwrap_or(compressed_size),
            name_length,
        })
    }
}

fn record_headers(
    common: CommonHeader,
    format: EntryFormat,
    local_offset: u32,
) -> (RecordHeader, RecordHeader) {
    let local = RecordHeader::Local {
        version_needed: VERSION_NEEDED,
        common,
        extra_length: 0,
    };
    let central = RecordHeader::Central {
        version_made_by: format.version_made_by,
        version_needed: VERSION_NEEDED,
        common,
        extra_length: 0,
        comment_length: 0,
        disk_number_start: 0,
        internal_attributes: 0,
        external_attributes: format.external_attributes,
        local_offset,
    };

    (local, central)
}

pub(crate) struct Records {
    pub(crate) local: Vec<u8>,
    pub(crate) central: Vec<u8>,
}

pub(crate) fn encode(entries: &[Entry<'_>], first_offset: u32) -> io::Result<Records> {
    let mut local = Vec::new();
    let mut central = Vec::new();
    let mut offset = first_offset;

    for entry in entries {
        let record = entry.encode(offset)?;
        let record_size = zip_size(
            record.local.len(),
            "The appended ZIP data exceeds the classic ZIP limit",
        )?;

        offset = offset
            .checked_add(record_size)
            .ok_or_else(|| invalid_record("The appended ZIP data exceeds the classic ZIP limit"))?;

        local.extend(record.local);
        central.extend(record.central);
    }

    Ok(Records { local, central })
}

fn encode_record(header: RecordHeader, capacity: usize, contents: &[&[u8]]) -> io::Result<Vec<u8>> {
    let mut output = Cursor::new(Vec::with_capacity(capacity));

    header.write(&mut output).map_err(binary_error)?;

    for contents in contents {
        output.write_all(contents)?;
    }

    Ok(output.into_inner())
}

struct Record {
    local: Vec<u8>,
    central: Vec<u8>,
}

#[derive(Clone, Copy)]
struct EntryFormat {
    flags: u16,
    compression_method: u16,
    version_made_by: u16,
    modified_date: u16,
    external_attributes: u32,
}

#[derive(BinWrite, Clone, Copy)]
#[bw(little)]
struct CommonHeader {
    flags: u16,
    compression_method: u16,
    modified_time: u16,
    modified_date: u16,
    crc32: u32,
    compressed_size: u32,
    uncompressed_size: u32,
    name_length: u16,
}

#[derive(BinWrite)]
#[bw(little)]
enum RecordHeader {
    #[bw(magic = 0x0403_4b50u32)]
    Local {
        version_needed: u16,
        common: CommonHeader,
        extra_length: u16,
    },

    #[bw(magic = 0x0201_4b50u32)]
    Central {
        version_made_by: u16,
        version_needed: u16,
        common: CommonHeader,
        extra_length: u16,
        comment_length: u16,
        disk_number_start: u16,
        internal_attributes: u16,
        external_attributes: u32,
        local_offset: u32,
    },
}

fn zip_size(length: usize, message: &'static str) -> io::Result<u32> {
    u32::try_from(length).map_err(|_| invalid_record(message))
}

fn binary_error(error: binrw::Error) -> io::Error {
    invalid_record(error.to_string())
}

fn invalid_record(message: impl Into<String>) -> io::Error {
    error::new(ErrorKind::InvalidData, message)
}
