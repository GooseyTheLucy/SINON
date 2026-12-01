// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use crate::error;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

const MAIN_CONFIG: &str = "MAINCONFIG.json";
const SYSTEM_PREFIX: &str = "S5W_SYSTEM_";
const SYSTEM_SUFFIX: &str = ".zip";
const PATCHED_FROM: u32 = 260820;

pub(crate) struct SourceUpdate {
    pub(crate) root: PathBuf,
    pub(crate) manifest: PathBuf,
    pub(crate) main_config: PathBuf,
    pub(crate) system_archive: PathBuf,
    pub(crate) software_version: String,
    pub(crate) files: Vec<PathBuf>,
    build_date: u32,
}

impl SourceUpdate {
    pub(crate) fn discover(root: PathBuf) -> io::Result<Self> {
        let files = regular_files(&root)?;
        let manifest = find_unique(&files, "version manifest", is_manifest)?;
        let main_config = find_unique(&files, MAIN_CONFIG, is_main_config)?;
        let system_archive = find_unique(&files, "SYSTEM archive", is_system_archive)?;
        let (software_version, build_date) = read_version(&manifest)?;

        Ok(Self {
            root,
            manifest,
            main_config,
            system_archive,
            software_version,
            files,
            build_date,
        })
    }

    pub(crate) fn requires_compatibility_warning(&self) -> bool {
        self.build_date >= PATCHED_FROM
    }
}

fn regular_files(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(directory)? {
        let entry = entry?;

        if entry.file_type()?.is_file() {
            files.push(entry.path());
        }
    }

    Ok(files)
}

fn find_unique(
    files: &[PathBuf],
    description: &str,
    predicate: impl Fn(&Path) -> bool,
) -> io::Result<PathBuf> {
    let mut matches = files.iter().filter(|path| predicate(path.as_path()));

    let selected = matches.next().ok_or_else(|| {
        error::new(
            ErrorKind::NotFound,
            format!("The update does not contain a {description}"),
        )
    })?;

    if matches.next().is_some() {
        return Err(error::new(
            ErrorKind::InvalidData,
            format!("The update contains multiple {description} files"),
        ));
    }

    Ok(selected.to_path_buf())
}

fn is_manifest(path: &Path) -> bool {
    path.extension() == Some(OsStr::new("ver"))
}

fn is_main_config(path: &Path) -> bool {
    path.file_name() == Some(OsStr::new(MAIN_CONFIG))
}

fn is_system_archive(path: &Path) -> bool {
    path.file_name()
        .and_then(OsStr::to_str)
        .is_some_and(|name| name.starts_with(SYSTEM_PREFIX) && name.ends_with(SYSTEM_SUFFIX))
}

fn read_version(manifest: &Path) -> io::Result<(String, u32)> {
    let contents = fs::read_to_string(manifest)?;
    let header = contents
        .lines()
        .next()
        .ok_or_else(|| error::new(ErrorKind::InvalidData, "The version manifest is empty"))?;
    let version = header
        .split('|')
        .nth(2)
        .filter(|version| !version.is_empty())
        .ok_or_else(|| {
            error::new(
                ErrorKind::InvalidData,
                "The version manifest has no software version",
            )
        })?;

    Ok((version.to_owned(), parse_build_date(version)?))
}

fn parse_build_date(version: &str) -> io::Result<u32> {
    let (_, date) = version.rsplit_once('.').ok_or_else(|| {
        error::new(
            ErrorKind::InvalidData,
            format!("The software version has no build date: {version}"),
        )
    })?;

    if date.len() != 6 {
        return Err(invalid_build_date(version));
    }

    date.parse().map_err(|_| invalid_build_date(version))
}

fn invalid_build_date(version: &str) -> io::Error {
    error::new(
        ErrorKind::InvalidData,
        format!("The software version has an invalid build date: {version}"),
    )
}
