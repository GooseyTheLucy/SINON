// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors

use std::io;
use std::io::ErrorKind;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixListener};

const SOCKET_NAME: &[u8] = b"SINON";

pub(crate) struct InstanceGuard {
    _listener: UnixListener,
}

pub enum AcquiredOutcome {
    Acquired(InstanceGuard),
    AlreadyRunning,
}
pub(crate) fn acquire() -> io::Result<AcquiredOutcome> {
    let address = SocketAddr::from_abstract_name(SOCKET_NAME)?;

    match UnixListener::bind_addr(&address) {
        Ok(listener) => Ok(AcquiredOutcome::Acquired(InstanceGuard {
            _listener: listener,
        })),
        Err(error) if error.kind() == ErrorKind::AddrInUse => Ok(AcquiredOutcome::AlreadyRunning),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_can_only_be_acquired_once() -> io::Result<()> {
        let first = acquire()?;
        assert!(matches!(&first, AcquiredOutcome::Acquired(_)));

        let second = acquire()?;
        assert!(matches!(second, AcquiredOutcome::AlreadyRunning));

        drop(first);

        let third = acquire()?;
        assert!(matches!(third, AcquiredOutcome::Acquired(_)));

        Ok(())
    }
}
