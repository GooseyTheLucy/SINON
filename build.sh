#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 SINON contributors

set -eu

cd "$(dirname "$0")"

cargo build --locked --release --target x86_64-unknown-linux-musl -p sinon-installer -p sinon-runtime -p sinon-uninstaller

cargo build --locked --release --target-dir target -p sinon-builder
