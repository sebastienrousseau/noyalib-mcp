<!-- SPDX-FileCopyrightText: 2026 Noyalib -->
<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR-0003: Move to rmcp 3.12.1 to drop the unmaintained chrono

Status: Accepted, 2026-12-05.

## Context

RUSTSEC-2026-0543 marks `chrono` unmaintained, with no patched release.
It reached this crate through `rmcp` 3.11.0, directly and through the
`chrono04` feature of `schemars`. The advisory was accepted in
`deny.toml` and `osv-scanner.toml`, but OpenSSF Scorecard kept reporting
it as an open vulnerability (code-scanning alert #25).

`rmcp` 3.12.0 made `chrono` optional (rust-sdk#1474). `rmcp` 3.12.1
replaces it with `jiff`, which it requires unconditionally.

## Options

1. Keep `rmcp` 3.11.0 and the accepted advisory. No new crates; the
   alert stays open.
2. Move to `rmcp` 3.12.1 with default features off. The lockfile goes
   from 229 to 224 crates.

## Decision

Option 2, approved by the maintainer by name on 2026-12-05 for these
five new crates, under the repository's no-new-dependency rule:

| Crate | Version | crates.io owner |
| :--- | :--- | :--- |
| `jiff` | 1.1.0 | BurntSushi |
| `jiff-core` | 1.1.0 | BurntSushi |
| `jiff-static` | 1.1.0 | BurntSushi |
| `portable-atomic` | 1.15.0 | taiki-e |
| `portable-atomic-util` | 0.2.8 | taiki-e |

None had a RustSec advisory on that date. The ten crates removed are
`chrono`, `iana-time-zone`, `iana-time-zone-haiku`,
`android_system_properties`, `core-foundation-sys`, `windows-core`,
`windows-implement`, `windows-interface`, `windows-result` and
`windows-strings`. The approval covers these five crates only.

## Consequences

- The RUSTSEC-2026-0543 ignore entries leave `deny.toml` and
  `osv-scanner.toml`, so `chrono` cannot return unnoticed.
- `rmcp` 3.12 answers a non-JSON POST body with 400 instead of 415;
  `tests/http.rs` asserts the new status.
- `cargo vet` reports the five new crates and `rmcp`/`rmcp-macros`
  3.12.1 as unvetted until the maintainer certifies them. Agents add no
  audits, exemptions or trust entries.
