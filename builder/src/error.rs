// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::io::{self, ErrorKind};
use std::path::Path;

pub(crate) enum PathProblem {
    MissingFilename,
    InvalidOutput,
    AlreadyExists,
}

pub(crate) fn new(kind: ErrorKind, message: impl Into<String>) -> io::Error {
    io::Error::new(kind, message.into())
}

pub(crate) fn path(problem: PathProblem, path: &Path) -> io::Error {
    let (kind, message) = match problem {
        PathProblem::MissingFilename => (ErrorKind::InvalidInput, "Missing filename for"),
        PathProblem::InvalidOutput => (ErrorKind::InvalidInput, "Invalid output directory:"),
        PathProblem::AlreadyExists => (ErrorKind::AlreadyExists, "Refusing to replace"),
    };

    new(kind, format!("{message} {}", path.display()))
}
