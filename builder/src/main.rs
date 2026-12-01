// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

mod error;
mod manifest;
mod output;
mod source_update;
mod transport;
mod zip_archive;
mod zip_records;

use clap::Parser;
use std::io;
use std::path::PathBuf;
use std::process;

use output::OutputDirectory;
use source_update::SourceUpdate;
use transport::Artifacts;

const ARTIFACTS: Artifacts<'static> = Artifacts {
    stage1: include_bytes!("../../installer/stage1.sh"),
    installer: include_bytes!("../../target/x86_64-unknown-linux-musl/release/sinon-installer"),
    runtime: include_bytes!("../../target/x86_64-unknown-linux-musl/release/sinon"),
};

#[derive(Parser)]
#[command(version, about = "Build a SINON installation update")]
struct Arguments {
    /// Directory containing the stock Hyundai update files.
    #[arg(long, value_name = "DIRECTORY")]
    update_dir: PathBuf,

    /// Directory to create for the modified update.
    #[arg(short, long, value_name = "DIRECTORY")]
    output: PathBuf,
}

fn main() {
    if let Err(error) = run(Arguments::parse()) {
        eprintln!("SINON builder failed: {error}");
        process::exit(1);
    }
}

fn run(arguments: Arguments) -> io::Result<()> {
    let update = SourceUpdate::discover(arguments.update_dir)?;
    let stock_layout = zip_archive::inspect(&update.system_archive)?;

    println!(
        "Stock update directory: {}\n\
         Software version: {}\n\
         Manifest: {}\n\
         MAINCONFIG: {}\n\
         SYSTEM archive: {}\n\
         SYSTEM ZIP entries: {}\n\
         SYSTEM central directory: {} bytes at offset {}",
        update.root.display(),
        update.software_version,
        update.manifest.display(),
        update.main_config.display(),
        update.system_archive.display(),
        stock_layout.entry_count,
        stock_layout.central_size,
        stock_layout.central_offset,
    );

    if update.requires_compatibility_warning() {
        eprintln!();
        eprintln!("WARNING: This firmware is dated 260820 or later.");
        eprintln!("Hyundai patched the flaw this installation method used in 260820.");
        eprintln!(
            "If you are completing a same-version upgrade (from 260820 or later), the current SINON installation method is not expected to work."
        );
    }

    println!("Building the SINON installer...");

    let output = OutputDirectory::create(&update, arguments.output)?;
    let system_archive = output.copied_path(&update.system_archive)?;
    let manifest = output.copied_path(&update.manifest)?;

    transport::apply(&system_archive, ARTIFACTS)?;
    manifest::update(&manifest, &system_archive)?;

    let final_layout = zip_archive::inspect(&system_archive)?;
    let destination = output.finish()?;

    println!(
        "SINON installer written to {}\n\
         SYSTEM ZIP entries: {}\n\
         SYSTEM central directory: {} bytes at offset {}",
        destination.display(),
        final_layout.entry_count,
        final_layout.central_size,
        final_layout.central_offset,
    );

    Ok(())
}
