# Changelog

## Unreleased

### Fixed

- --help prints usage to stdout and exits 0 (2026-12-15, `8078011`)
- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `d5e0b40`)

### Changed

- fix clippy lints in tests and top-process sorting (2026-12-06, `c367343`)
- persistent process accounting and billing CLI (2026-12-06, `bf4b9b7`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `5c3544d`)
