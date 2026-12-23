# SigmaOS-ac

This crate is currently an empty no_std library scaffold. No ac command or other component behavior is implemented; the existing test only checks basic arithmetic.

## Overview

`SigmaOS-ac` — Provides accounting functionality for process accounting, including command execution tracking, resource usage monitoring, and billing reports. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-ac` provides process accounting used by Debian-track system accounting flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-ac`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] ac output format matches Debian `acct`/`sa` reference behavior on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `acct`/`sa` stable releases and backport safe accounting semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every ac flag vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run ac tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible accounting-record output for deterministic system-usage fixtures.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
