// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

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

    println!("Staged root available at {}", staged_root.display());

    Ok(())
}
