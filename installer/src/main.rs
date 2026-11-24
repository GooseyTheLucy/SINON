// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

mod installation;
mod settings_confirmation;
mod smack_override;
mod staged_root;

use std::io;
use std::process;

fn main() {
    if let Err(error) = run() {
        eprintln!("SINON installer failed: {error}");
        process::exit(1);
    }
}

fn run() -> io::Result<()> {
    let staged_root = staged_root::wait()?;

    installation::install(&staged_root)?;
    smack_override::apply(&staged_root)?;
    settings_confirmation::apply(&staged_root)?;
    installation::enable_runtime_service(&staged_root)
}
