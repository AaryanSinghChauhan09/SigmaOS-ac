# SigmaOS-ac Component Wiki

Provides accounting functionality for process accounting, including command execution tracking, resource usage monitoring, and billing reports

## Component contract

- **Provides:** `sigmaos-ac`
- **Depends on:** SigmaOS-system
- **Maturity:** Implemented
- **Language:** rust

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

- Run the build/test/lint gates documented in `AGENTS.md` and `README.md`
  before committing (e.g. `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt --check` for Rust crates).
- Agents must read `.agents/skills/sigmaos-ac-maintenance/SKILL.md` before changing code, tests, manifests, or docs.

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

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation status is established from the component repository's source, CI, and release evidence.*
