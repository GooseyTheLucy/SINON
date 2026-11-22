// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

mod instance;
mod media_detection;

use std::io;

use instance::AcquiredOutcome;

fn main() -> io::Result<()> {
    let _instance = match instance::acquire()? {
        AcquiredOutcome::Acquired(instance) => instance,
        AcquiredOutcome::AlreadyRunning => return Ok(()),
    };

    println!("SINON version {}", env!("CARGO_PKG_VERSION"));

    Ok(())
}
