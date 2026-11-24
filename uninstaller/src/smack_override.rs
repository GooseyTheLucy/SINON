// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::fs::{self, File};
use std::io;
use std::path::Path;

const SMACK_SETUP: &str = "etc/smack_setup.sh";
const OVERRIDE_MARKER: &str = "# SINON SMACK OVERRIDE";

const ONLYCAP_COMMAND: &str = r#"echo "Privileged" > /sys/fs/smackfs/onlycap"#;

const PERMISSIVE_RETURN: &str = concat!(
    "\t# SINON SMACK OVERRIDE\n",
    "\techo \"1\" > /sys/fs/smackfs/bringup-switch\n",
    "\treturn 0",
);

pub(crate) fn remove(root: &Path) -> io::Result<()> {
    let path = root.join(SMACK_SETUP);
    let original = fs::read_to_string(&path)?;
    let restored = restore_script(&original)?;

    fs::write(&path, restored)?;
    File::open(path)?.sync_all()
}

fn restore_script(script: &str) -> io::Result<String> {
    let (disabled_line, original_line) = disabled_onlycap_line(script)?;
    let override_block = format!("\n{PERMISSIVE_RETURN}");

    if script.matches(&override_block).count() != 1 {
        return Err(invalid_script(
            "The SINON permissive return is missing or ambiguous",
        ));
    }

    Ok(script
        .replacen(disabled_line, original_line, 1)
        .replacen(&override_block, "", 1))
}

fn disabled_onlycap_line(script: &str) -> io::Result<(&str, &str)> {
    let prefix = format!("{OVERRIDE_MARKER}: ");
    let mut matches = script.lines().filter_map(|line| {
        let original = line.strip_prefix(&prefix)?;

        (original.trim() == ONLYCAP_COMMAND).then_some((line, original))
    });

    let disabled = matches
        .next()
        .ok_or_else(|| invalid_script("The disabled SMACK onlycap command was not found"))?;

    if matches.next().is_some() {
        return Err(invalid_script(
            "Multiple disabled SMACK onlycap commands were found",
        ));
    }

    Ok(disabled)
}

fn invalid_script(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
