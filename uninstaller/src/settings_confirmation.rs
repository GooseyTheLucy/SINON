// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::fs::{self, DirEntry, File};
use std::io;
use std::path::{Path, PathBuf};

const APP_SETUP: &str = "app/share/AppSetup";
const VERSION_SCREEN: &str = "general/Q_AppSettingSysInfoVersion.qml";
const UNINSTALL_MARKER: &str = "// SINON UNINSTALLER MARKER";

pub(crate) fn remove(root: &Path) -> io::Result<usize> {
    let screens = find_version_screens(root)?;
    let mut rewrites = Vec::with_capacity(screens.len());

    for path in screens {
        let original = fs::read_to_string(&path)?;
        rewrites.push((path, remove_settings_row(original)?));
    }

    let removed = rewrites.len();

    for (path, contents) in rewrites {
        fs::write(&path, contents)?;
        File::open(path)?.sync_all()?;
    }

    Ok(removed)
}

fn find_version_screens(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut screens = Vec::new();

    for entry in fs::read_dir(root.join(APP_SETUP))? {
        if let Some(screen) = version_screen(entry?)? {
            screens.push(screen);
        }
    }

    screens.sort();

    if screens.is_empty() {
        return Err(invalid_data(
            "No AppSetup Software Information screens were found",
        ));
    }

    Ok(screens)
}

fn version_screen(entry: DirEntry) -> io::Result<Option<PathBuf>> {
    let name = entry.file_name();

    if !entry.file_type()?.is_dir() || !name.to_string_lossy().starts_with("qml_") {
        return Ok(None);
    }

    let path = entry.path().join(VERSION_SCREEN);

    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_file() => Ok(Some(path)),
        Ok(_) => Err(invalid_data(format!(
            "{} is not a regular file",
            path.display()
        ))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn remove_settings_row(mut source: String) -> io::Result<String> {
    let row = marked_row(&source)?;
    source.replace_range(row, "");

    Ok(source)
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn marked_row(source: &str) -> io::Result<std::ops::Range<usize>> {
    let mut marked = None;
    let mut offset = 0;

    for line in source.split_inclusive('\n') {
        if line.trim_end().ends_with(UNINSTALL_MARKER) {
            if marked.is_some() {
                return Err(invalid_data(
                    "The Software Information screen contains multiple SINON entries",
                ));
            }
            marked = Some(offset..offset + line.len());
        }

        offset += line.len();
    }

    marked.ok_or_else(|| {
        invalid_data("The Software Information screen does not contain a SINON entry")
    })
}
