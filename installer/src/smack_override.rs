// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::fs::{self, File};
use std::io;
use std::path::Path;

const SMACK_SETUP: &str = "etc/smack_setup.sh";
const OVERRIDE_MARKER: &str = "# SINON SMACK OVERRIDE";

const ONLYCAP_COMMAND: &str = r#"echo "Privileged" > /sys/fs/smackfs/onlycap"#;
const FINAL_CHECK_FUNCTION: &str = "check_label_final() {";

const PERMISSIVE_RETURN: &str = concat!(
    "\t# SINON SMACK OVERRIDE\n",
    "\techo \"1\" > /sys/fs/smackfs/bringup-switch\n",
    "\treturn 0",
);

pub(crate) fn apply(root: &Path) -> io::Result<()> {
    let path = root.join(SMACK_SETUP);
    let original = fs::read_to_string(&path)?;

    let onlycap = unique_line(&original, ONLYCAP_COMMAND)?;
    let final_check = unique_line(&original, FINAL_CHECK_FUNCTION)?;

    let disabled_onlycap = format!("{OVERRIDE_MARKER}: {onlycap}");
    let permissive_check = format!("{final_check}\n{PERMISSIVE_RETURN}");

    let patched = original.replacen(onlycap, &disabled_onlycap, 1).replacen(
        final_check,
        &permissive_check,
        1,
    );

    fs::write(&path, patched)?;
    File::open(path)?.sync_all()
}

fn unique_line<'a>(script: &'a str, expected: &str) -> io::Result<&'a str> {
    let mut matches = script.lines().filter(|line| line.trim() == expected);

    let line = matches
        .next()
        .ok_or_else(|| invalid_script(&format!("Missing `{expected}`")))?;

    if matches.next().is_some() {
        return Err(invalid_script(&format!(
            "Found multiple `{expected}` lines"
        )));
    }

    Ok(line)
}

fn invalid_script(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
