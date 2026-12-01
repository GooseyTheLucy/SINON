# Instructions for coding agents

This file defines repository-wide guidance for any coding agent working on SINON.

## Project

SINON is a small, reversible jailbreak foundation for supported Hyundai Motor Group Standard-class Gen5W (`S5W_L`) systems using the UNECE updater path. It consists of:

- `builder`: creates the installation update on the host.
- `installer`: modifies the staged root filesystem.
- `runtime`: provides the persistent USB payload runner.
- `uninstaller`: removes SINON and restores affected system state.

Consult `README.md` when work affects project scope, compatibility, or responsible use. Consult `CONTRIBUTING.md` when preparing a contribution or merge request.

## Working mode

Match the user’s requested mode:

- For review, explanation, investigation, or diagnosis, inspect the repository without modifying it.
- When asked to guide an implementation, provide exact file locations and coherent code or complete replacements, but do not edit files.
- When asked to implement a change, modify only the files required for that change.
- Do not create branches, commits, tags, merge requests, or pushes unless explicitly requested.
- Preserve existing user changes and avoid unrelated formatting or cleanup.

Inspect the affected flow before proposing code. Do not infer the architecture from an isolated snippet.

## Human responsibility

SINON is human-led. Agents support human judgment; they do not replace it.

- Treat agent-produced work as a proposal until a human has reviewed, understood, and accepted it.
- Explain reasoning, evidence, trade-offs, and uncertainty in terms a human maintainer can verify.
- Leave final decisions about project scope, architecture, compatibility claims, safety, persistent system changes, and release readiness to a human.
- When asked to guide an implementation, help the human understand and perform the work rather than taking control of it.
- Keep proposed work within a scope that a human maintainer can reasonably review, explain, and maintain.
- Request human direction when evidence conflicts or a choice would materially change behaviour. Do not interrupt routine, reversible, in-scope work that has already been authorised.

## Evidence

Use this evidence order when evaluating behaviour:

1. Results observed on a physical head unit.
2. A previously proven artifact or implementation.
3. Artifact inspection or emulation.
4. Source-code analysis.
5. Hypothesis.

State which kind of evidence supports a conclusion. Compilation, builder acceptance, or similarity to another vehicle does not establish physical compatibility.

Do not replace a proven installation mechanism merely because another design appears cleaner. The update transport, ZIP structure, crash trigger, staged-root timing, SMACK context, and installation order are compatibility-critical behaviour.

When evidence and an apparently cleaner design disagree, preserve the proven behaviour and investigate the disagreement.

## Engineering

Write code for a human maintainer:

- Prefer the smallest complete solution to the requested problem.
- Do not add speculative refactoring, infrastructure, dependencies, or files.
- Remove genuinely duplicated behaviour rather than merely moving duplication into another function.
- Introduce an abstraction only when it names a real project concept, centralises an invariant, or meaningfully simplifies multiple callers.
- Avoid forwarding helpers, expressions that combine unrelated decisions, cryptic iterator chains, deep nesting, and repetitive line-by-line construction.
- Do not compress straightforward logic solely to reduce its line count.
- Use descriptive domain names rather than generic implementation names.
- Keep related operations together and separate independent responsibilities.
- Write comments for non-obvious reasons, constraints, or evidence. Do not narrate self-explanatory code.
- Handle failures deliberately. Do not discard meaningful errors without a known reason.
- Write user-facing errors as complete, sentence-case messages.
- Aim to keep source files below 10,000 characters, including after modifying an existing file. Split larger files only along coherent responsibilities.

The goal is not maximum abstraction or minimum lines. The goal is direct code whose structure makes its behaviour and constraints easy to understand.

## Compatibility and system changes

Keep root-filesystem changes minimal and reversible.

Any persistent installation change must be considered alongside recovery and uninstallation. Do not add a persistent file or modification without determining how it will be removed safely.

Do not modify official update inputs in place. Builder output must be written separately.

Do not deploy to a vehicle or head unit, modify removable media, or perform other external writes unless explicitly requested.

Do not add proprietary firmware, extracted vendor files, credentials, keys, or personal information to the repository.

## Validation

For Rust changes, run:

```sh
cargo fmt --all --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

When packaged binaries, embedded assets, installation, runtime behaviour, or uninstallation are affected, also run:

```sh
./build.sh
```

Run relevant tests when they exist or when a change introduces them. Tests should protect meaningful behaviour or a known regression rather than exist only to increase a count.

Before handing work back:

- inspect the final diff
- run `git diff --check`
- report which checks were run
- report anything that remains untested
- distinguish host validation from physical head-unit testing.

Never claim that a check passed if it was not run.

## Contributions

Follow the responsible-use and AI-disclosure policies in `README.md` and `CONTRIBUTING.md`.

New source files must include the project’s SPDX and copyright header using the appropriate comment syntax.

For Rust:

```text
// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 SINON contributors
```

For shell:

```text
# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 SINON contributors
```