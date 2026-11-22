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

#[cfg(test)]
mod tests {
    use super::*;

    fn mounts(paths: &[&str]) -> HashSet<PathBuf> {
        paths.iter().copied().map(PathBuf::from).collect()
    }

    fn mounted(path: &str) -> MediaEvent {
        MediaEvent::Mounted(PathBuf::from(path))
    }

    fn unmounted(path: &str) -> MediaEvent {
        MediaEvent::Unmounted(PathBuf::from(path))
    }

    #[test]
    fn parses_mount_points() {
        let mount_table = r#"/dev/mmcblk0p5 / ext4 rw 0 0
/dev/sdb1 /run/media/SINON\040USB exfat rw 0 0
"#;

        assert_eq!(
            parse_mount_points(mount_table),
            mounts(&["/", "/run/media/SINON USB"])
        );
    }

    #[test]
    fn decodes_mount_paths() {
        let cases = [
            (
                r"/run/media/space\040tab\011newline\012backslash\134",
                "/run/media/space tab\tnewline\nbackslash\\",
            ),
            (r"/run/media/SINON\999USB", r"/run/media/SINON\999USB"),
            (r"/run/media/SINON\134040USB", r"/run/media/SINON\040USB"),
        ];

        for (encoded, expected) in cases {
            assert_eq!(
                decode_path(encoded),
                PathBuf::from(expected),
                "failed to decode {encoded}"
            );
        }
    }

    #[test]
    fn detects_mount_changes() {
        let mut detector = MediaDetector::new();

        let initial = mounts(&["/", "/run/media/A"]);
        assert_eq!(
            detector.update(initial.clone()),
            vec![mounted("/"), mounted("/run/media/A")]
        );

        assert!(detector.update(initial).is_empty());

        let changed = mounts(&["/", "/run/media/B"]);
        assert_eq!(
            detector.update(changed),
            vec![mounted("/run/media/B"), unmounted("/run/media/A"),]
        );
    }
}
