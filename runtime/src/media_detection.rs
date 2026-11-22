// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::PathBuf;

const MOUNTS_PATH: &str = "/proc/self/mounts";
const MOUNT_ESCAPES: [(&str, &str); 4] =
    [("040", " "), ("011", "\t"), ("012", "\n"), ("134", "\\")];

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum MediaEvent {
    Mounted(PathBuf),
    Unmounted(PathBuf),
}

#[derive(Default)]
pub(crate) struct MediaDetector {
    known_mounts: HashSet<PathBuf>,
}

pub(crate) fn mount_points() -> io::Result<HashSet<PathBuf>> {
    let mounts = fs::read_to_string(MOUNTS_PATH)?;

    Ok(parse_mount_points(&mounts))
}

fn parse_mount_points(mounts: &str) -> HashSet<PathBuf> {
    mounts
        .lines()
        .filter_map(|line| line.split_whitespace().nth(1))
        .map(decode_path)
        .collect()
}

fn decode_path(mut encoded: &str) -> PathBuf {
    let mut decoded = String::with_capacity(encoded.len());

    while let Some((plain, escape)) = encoded.split_once('\\') {
        decoded.push_str(plain);

        let (replacement, remainder) = decode_escape(escape);
        decoded.push_str(replacement);
        encoded = remainder;
    }

    decoded.push_str(encoded);

    PathBuf::from(decoded)
}

fn decode_escape(encoded: &str) -> (&'static str, &str) {
    for (escape, replacement) in MOUNT_ESCAPES {
        if let Some(remainder) = encoded.strip_prefix(escape) {
            return (replacement, remainder);
        }
    }

    ("\\", encoded)
}

fn difference_events(
    included: &HashSet<PathBuf>,
    excluded: &HashSet<PathBuf>,
    make_event: fn(PathBuf) -> MediaEvent,
) -> Vec<MediaEvent> {
    let mut paths: Vec<_> = included.difference(excluded).cloned().collect();
    paths.sort();

    paths.into_iter().map(make_event).collect()
}

impl MediaDetector {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn scan(&mut self) -> io::Result<Vec<MediaEvent>> {
        let current_mounts = mount_points()?;

        Ok(self.update(current_mounts))
    }

    fn update(&mut self, current_mounts: HashSet<PathBuf>) -> Vec<MediaEvent> {
        let mut events =
            difference_events(&current_mounts, &self.known_mounts, MediaEvent::Mounted);

        events.extend(difference_events(
            &self.known_mounts,
            &current_mounts,
            MediaEvent::Unmounted,
        ));

        self.known_mounts = current_mounts;

        events
    }
}
