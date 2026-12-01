// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

mod installation;
mod settings_confirmation;
mod smack_override;
mod staged_root;

use std::fs;
use std::io;
use std::process;

fn main() {
    if let Err(error) = run() {
        eprintln!("error={error}");
        process::exit(1);
    }
}

fn run() -> io::Result<()> {
    report_start();

    let staged_root = staged_root::wait()?;
    report("staged-root-ready");

    installation::install(&staged_root)?;
    report("runtime-installed");

    smack_override::apply(&staged_root)?;
    report("smack-override-applied");

    settings_confirmation::apply(&staged_root)?;
    report("settings-confirmation-applied");

    installation::enable_runtime_service(&staged_root)?;
    report("installation-complete");

    Ok(())
}

fn report_start() {
    eprintln!("version={}", env!("CARGO_PKG_VERSION"));

    match fs::read_to_string("/proc/self/attr/current") {
        Ok(subject) => eprintln!("installer_smack_subject={}", subject.trim()),
        Err(error) => eprintln!("installer_smack_subject=unavailable ({error})"),
    }

    report("installer-started");
}

fn report(stage: &str) {
    eprintln!("stage={stage}");
}
