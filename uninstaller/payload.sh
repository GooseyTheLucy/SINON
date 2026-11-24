#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 SINON contributors

payload_directory=$(CDPATH= cd -- "$(dirname "$0")" && pwd -P) || exit 1
temporary=/tmp/sinon-uninstaller

cp "$payload_directory/sinon-uninstaller" "$temporary" || exit 1
chmod 0700 "$temporary" || exit 1

exec "$temporary"