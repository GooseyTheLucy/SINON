# Contributing to SINON

Contributions to SINON are welcome.

SINON modifies vehicle infotainment software, so changes must be understandable, focused, and supported by appropriate evidence. A change compiling successfully does not prove that it works on a head unit.

## Project scope

SINON is a small foundation for installing and running software on supported systems. Contributions should support its installer, runtime, uninstaller, builder, compatibility, recovery, or documentation.

Vehicle-feature modifications generally belong in separate projects such as Overripe rather than SINON itself. Read the project philosophy in [README.md](README.md) before proposing a substantial feature.

Contributions that conflict with SINON’s responsible-use policy will be rejected.

## Before contributing

Before beginning substantial work:

- Check existing issues and merge requests for related work
- Discuss changes that affect compatibility, installation, recovery, uninstallation, or the update transport before implementing them
- Base compatibility claims on evidence rather than assumptions about similar vehicles or software
- Do not submit proprietary Hyundai software, extracted firmware, credentials, private keys, or other material you do not have permission to distribute

Small corrections and clearly scoped fixes do not require prior discussion.

## Development environment

The project is developed and built on Linux. Windows contributors should use WSL.

The workspace contains four Rust programs:

- `builder` creates a modified installation update from an official update
- `installer` installs SINON into the staged root filesystem
- `runtime` detects USB media and runs payloads
- `uninstaller` removes SINON and restores the affected system state

Build all release artifacts from the repository root:

```sh
./build.sh
```

The build script compiles the installer, runtime, and uninstaller for the head unit before compiling the native builder.

## Engineering standards

SINON is intended to remain human-first: a contributor should be able to read the code, explain it, and understand its consequences.

When making a change:

- Prefer the smallest complete solution to the problem
- Keep each change focused on one purpose
- Do not include speculative refactoring or unrelated cleanup
- Preserve physically proven behaviour unless the change is intended to alter it
- Prefer direct, descriptive code over clever iterator chains, deeply nested control flow, or unnecessary abstractions
- Extract genuinely repeated behaviour, but do not introduce helpers that merely rename or forward a single operation
- Use names that describe the project concept rather than the implementation mechanism
- Write comments to explain non-obvious reasons, constraints, or evidence—not to narrate the code
- Handle or deliberately contain errors, do not silently discard a meaningful failure without a documented reason
- Write user-facing errors as complete, sentence-case messages
- Avoid adding dependencies when the standard library or an existing dependency provides a clear solution
- Aim to keep source files small. Larger files should contain responsibilities that can be separated cleanly rather than being divided arbitrarily

Shell scripts must remain compatible with `/bin/sh` unless the file explicitly declares another shell.

## Validation

Run these checks before submitting Rust changes:

```sh
cargo fmt --all --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Run `./build.sh` when a change affects packaged artifacts, build order, embedded files, installation, runtime behaviour, or uninstallation.

## Evidence and compatibility

Describe evidence precisely. In particular, distinguish between:

- source inspection
- successful compilation
- host-side testing
- artifact inspection
- emulation
- testing on a physical head unit

Do not describe behaviour as confirmed on a vehicle when it has only been inferred or tested elsewhere.

Physical test reports should include, where known:

- vehicle and model year
- market or region
- installed software version
- update software version
- the exact operation tested
- the observed result

Changes to the update transport, archive structure, staged-root detection, SMACK handling, installation order, or persistent files require especially careful comparison with the last known-working implementation.

## Issues

Bug reports should contain enough information to reproduce or investigate the problem. Include the relevant versions, commands, logs, and observed behaviour where possible.

Remove credentials, private information, proprietary files, and unnecessary vehicle-identifying information before posting.

If AI-assisted tools contributed to the report or analysis, disclose that use.

## Merge requests

A merge request should explain:

- what changed
- why the change is needed
- how it was validated
- what remains untested
- whether compatibility or persistent system state is affected
- whether recovery or uninstallation behaviour changes

Keep commits focused and reviewable. Do not combine a functional change with broad formatting or unrelated cleanup.

A contributor must understand and be able to explain every part of the submitted change.

## AI-assisted tools

AI-assisted tools are permitted, but their use must be disclosed in issues, merge requests, and other submitted contributions.

The disclosure should identify:

- the tool used
- what it was used for
- which parts of the contribution it materially influenced
- how the resulting work was reviewed and validated

AI output must not be submitted without being understood. Contributors remain responsible for the accuracy, quality, licensing, and consequences of everything they submit.

Every contribution is reviewed according to the same engineering standards regardless of which tools were used to produce or review it.

## Responsible use

Contributions intended to facilitate unlawful access, non-consensual surveillance, deliberate property damage, the defeat of driver-distraction protections while driving, or other similarly harmful uses will be rejected.

The complete policy is documented in [README.md](README.md#responsible-use).

## Licensing

By contributing to SINON, you agree that your contribution may be distributed under the [GNU General Public License version 3 only](LICENSE).

New source files should use the project header:

```text
// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors
```