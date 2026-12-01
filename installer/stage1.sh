#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 SINON contributors

export PATH=/sbin:/bin:/usr/sbin:/usr/bin

installer=/tmp/sinon-installer
runtime=/tmp/sinon-runtime
run_guard=/run/sinon-installer

printf '0\n' > /proc/sys/fs/suid_dumpable
printf '%s\n' '|/usr/bin/dlt-cdh %t %p %s %e' > /proc/sys/kernel/core_pattern

[ -s "$installer" ] || exit 1
[ -s "$runtime" ] || exit 1

chmod 0755 "$installer" || exit 1
cd / || exit 1

if ! mkdir "$run_guard" 2>/dev/null; then
    [ -d "$run_guard" ] && exit 0
    exit 1
fi

# Ignore hangups because the installer must survive the coredump helper exiting
trap '' HUP

"$installer" </dev/null >/dev/null 2>&1 &

exit 0
