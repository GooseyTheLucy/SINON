// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::fs::{self, DirEntry, File};
use std::io;
use std::path::{Path, PathBuf};

const APP_SETUP: &str = "app/share/AppSetup";
const VERSION_SCREEN: &str = "general/Q_AppSettingSysInfoVersion.qml";
const MODEL_DATA: &str = "property var modelData: [";
const UNINSTALL_MARKER: &str = "// SINON UNINSTALLER MARKER";

pub(crate) fn apply(root: &Path) -> io::Result<()> {
    let screens = find_version_screens(root)?;
    let mut patches = Vec::with_capacity(screens.len());

    for path in screens {
        let original = fs::read_to_string(&path)?;
        patches.push((path, add_settings_row(original)?));
    }

    for (path, contents) in patches {
        fs::write(&path, contents)?;
        File::open(path)?.sync_all()?;
    }

    Ok(())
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

fn add_settings_row(mut source: String) -> io::Result<String> {
    let insertion = model_end(&source)?;
    let version = env!("CARGO_PKG_VERSION");
    let row = format!(
        "    {{ itemVisible: true, name1: \"SINON\", name2: \"{version}\" }}, {UNINSTALL_MARKER}\n"
    );

    source.insert_str(insertion, &row);

    Ok(source)
}

fn model_end(source: &str) -> io::Result<usize> {
    let mut inside_model = false;
    let mut model_end = None;
    let mut offset = 0;

    for line in source.split_inclusive('\n') {
        let line_text = line.trim();

        if line_text.ends_with(UNINSTALL_MARKER) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "The Software Information screen already contains a SINON entry",
            ));
        }

        if line_text == MODEL_DATA {
            if inside_model || model_end.is_some() {
                return Err(invalid_data(
                    "The Software Information file contains multiple modelData arrays",
                ));
            }

            inside_model = true;
        } else if inside_model && line_text == "]" {
            model_end = Some(offset);
            inside_model = false;
        }

        offset += line.len();
    }

    model_end.ok_or_else(|| invalid_data("The Software Information modelData array is incomplete"))
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
