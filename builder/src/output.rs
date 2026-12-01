// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::error::{self, PathProblem};
use crate::source_update::SourceUpdate;

pub(crate) struct OutputDirectory {
    working: PathBuf,
    destination: PathBuf,
    finished: bool,
}

impl OutputDirectory {
    pub(crate) fn create(update: &SourceUpdate, destination: PathBuf) -> io::Result<Self> {
        let working = working_path(&destination)?;

        require_available(&destination)?;
        require_available(&working)?;
        fs::create_dir(&working)?;

        let output = Self {
            working,
            destination,
            finished: false,
        };

        output.copy_files(&update.files)?;

        Ok(output)
    }

    pub(crate) fn copied_path(&self, source: &Path) -> io::Result<PathBuf> {
        let name = source
            .file_name()
            .ok_or_else(|| error::path(PathProblem::MissingFilename, source))?;

        Ok(self.working.join(name))
    }

    pub(crate) fn finish(mut self) -> io::Result<PathBuf> {
        fs::rename(&self.working, &self.destination)?;
        self.finished = true;

        Ok(self.destination.clone())
    }

    fn copy_files(&self, files: &[PathBuf]) -> io::Result<()> {
        for source in files {
            fs::copy(source, self.copied_path(source)?)?;
        }

        Ok(())
    }
}

impl Drop for OutputDirectory {
    fn drop(&mut self) {
        if !self.finished {
            let _ = fs::remove_dir_all(&self.working);
        }
    }
}

fn working_path(destination: &Path) -> io::Result<PathBuf> {
    let name = destination
        .file_name()
        .ok_or_else(|| error::path(PathProblem::InvalidOutput, destination))?;

    let mut working_name = OsString::from(".");

    working_name.push(name);
    working_name.push(".sinon-building");

    Ok(destination.with_file_name(working_name))
}

fn require_available(path: &Path) -> io::Result<()> {
    if path.try_exists()? {
        return Err(error::path(PathProblem::AlreadyExists, path));
    }

    Ok(())
}
