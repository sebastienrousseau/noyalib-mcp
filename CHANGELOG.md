<!-- SPDX-FileCopyrightText: 2026 Noyalib -->
<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Changelog

All notable changes to `noyalib-mcp` are documented here.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
and versions in lockstep with the
[`noyalib`](https://github.com/sebastienrousseau/noyalib) core crate —
see that repository's `CHANGELOG.md` for the release-wide notes.

## [Unreleased]

### Added

- The server has a manual page, `man noyalib-mcp`, in `docs/noyalib-mcp.1`. It
  is written by hand, because the server reads its own arguments, and
  a test compares it with `--help` both ways. `make install` and
  `make uninstall` are new and take `PREFIX` and `DESTDIR`, and the
  release archives carry the page. A new CI job fails when the page is missing or `man` warns about it.

### Changed

- serde, serde_core and serde_derive move from 1.0.229, which was
  yanked upstream, to 1.0.230 in both lockfiles, with cargo-vet delta
  audits.
- The MCP Inspector check requires `ws` 8.23.4 or later, so no version
  affected by GHSA-25qv-j4h4-x525 (denial of service when parsing
  WebSocket frames) can resolve. The check is not part of the crate.

## [v0.0.65] - 2026-12-07

### Security

- `serde_json` 1.0.157, now the minimum in the manifest, so no
  version affected by RUSTSEC-2026-0649 (a `RawValue` taken from a
  `Map` skips JSON validation) or RUSTSEC-2026-0650 (stack overflow
  parsing deeply nested input into a `Value`) can resolve. Every
  lockfile moves from 1.0.154 or earlier.

### Fixed

- The legacy SSE message endpoint finds the session before it parses
  a posted body: an unknown session is `404` with nothing
  deserialized, where a malformed body there used to be `400`. The
  2 MiB cap is now explicit, and a body must be a JSON object.

### Changed

- The exact core pin advances to `=0.0.65`. The core now reports a
  non-printable character in a scalar or comment at the character
  itself, not where scanning stopped (noyalib #552), and its
  `validate-schema` feature moves to jsonschema 0.63.
- `glama.json` names the six tools and three transports the server
  has, offers `cargo install`, and drops tags that describe the core
  library rather than the server. The README's Glama badge matches
  the house form.

### Dependencies

- `rmcp` 3.12.1 with default features off, which drops `chrono`
  (unmaintained, RUSTSEC-2026-0543) and nine crates it brought; rmcp
  now uses `jiff`. The advisory's ignore entries in `deny.toml` and
  `osv-scanner.toml` are gone, so `chrono` cannot return unnoticed.
- The fuzz harness (`fuzz/`) moves to `rmcp` 3.12.1 with default
  features off as well. Its lockfile still held rmcp 3.9.0 and
  `chrono`, which kept Scorecard's Vulnerabilities alert open after the
  main lockfile was clean.
- `uuid` 1.29.3 in the lockfile (#162); `rmcp` 3.11.0 (#163) is
  superseded by 3.12.1.
- GitHub Actions group update (#164).
- `cross-spawn` 7.1.2 in the MCP Inspector check's lockfile
  (`tests/inspector`), through an override: 7.0.6 carried
  GHSA-ghv9-86vm-4v8m and GHSA-m6qr-m48x-3xhh, which failed the
  check's `npm audit` step.
- `pin-project-lite` 0.2.19: 0.2.17 was yanked, and 0.2.19 fixes
  macro parsing that accepted a `Drop` pattern breaking the pin drop
  guarantee.
- GitHub Actions group update (#167).
- `regex` 1.13.2 in the lockfiles, which jsonschema 0.63 needs.

## [v0.0.64] - 2026-11-24

### Changed

- The exact core pin, `server.json`, `glama.json` and the npm wrapper
  advance to 0.0.64. The core's change is a faster scanner path for
  printable-ASCII plain and block scalars; it accepts and refuses
  exactly what v0.0.63 did, so tool behaviour is unchanged.

### Dependencies

- `rmcp` 3.10.0 and `rmcp-macros` 3.11.0 in the lockfile (#159).
- GitHub Actions: `taiki-e/install-action` 2.90.5 (#160).
- Container build image: `rust:1.100-bookworm` (#158). The crate's
  minimum Rust version is unchanged.

## [v0.0.63] - 2026-11-20

### Changed

- The exact core pin, `server.json`, `glama.json` and the npm wrapper
  advance to 0.0.63. The core's only change in this release is in
  `cst::Document::insert_entry_value`, which now double-quotes a
  multi-line string holding a C1 control other than NEL, U+FFFE, U+FFFF
  or a byte order mark (noyalib#533). No tool here calls it:
  `noyalib_set` and `noyalib_set_multidoc` splice the caller's fragment
  through `Document::set`, so tool behaviour is unchanged.

### Dependencies

- GitHub Actions: taiki-e/install-action 2.90.3 and actions/setup-python
  7.1.0, from the github-actions group (#156); the shared core workflows
  run from the v0.0.62 release commit.
- cargo-vet records the core 0.0.62 -> 0.0.63 delta
  (`supply-chain/reviews/v0.0.63.md`).

### Security

- The release job's wrapper check unpacks the packed npm tarball with
  `tar` instead of `npm install`, which OpenSSF Scorecard counted as an
  unpinned dependency (code-scanning alert #26).
- `osv-scanner.toml` now accepts RUSTSEC-2026-0543 (unmaintained
  chrono, required by rmcp), matching `deny.toml`, so Scorecard's
  Vulnerabilities check stops reporting it (code-scanning alert #25).

## [v0.0.62] - 2026-11-17

v0.0.61 was never published: on 2026-11-15 the maintainer folded it into
this release, in lockstep with the core, so the registry goes from
v0.0.60 to v0.0.62. Every v0.0.61 change below ships here.

### Changed

- **Breaking:** the core refuses a byte order mark (U+FEFF) inside plain
  and block scalars and comments, as YAML 1.2.2 requires; quoted scalars
  and a document prefix keep it. Tools that parse such input now return
  a parse error.
- **Breaking:** error paths bracket sequence indices (`items[0].name`,
  was `items.0.name`).
- The exact core pin, `server.json`, `glama.json` and the npm wrapper
  advance to 0.0.62.

### Dependencies

- GitHub Actions: cosign-installer 4.1.3, codeql-action 4.39.3 and three
  more pins from the github-actions group (#154).
- uuid 1.29.2 in Cargo.lock, with a cargo-vet delta audit (#153).
- RUSTSEC-2026-0543 (chrono unmaintained) is accepted in deny.toml: rmcp
  requires chrono in every release, and no patched chrono exists. The
  entry comes out once rmcp drops it (modelcontextprotocol/rust-sdk#1469).

## [v0.0.61] - Not published

Folded into v0.0.62 (2026-11-15); there is no v0.0.61 tag or registry
release.

### Changed

- `resources/list` and `resources/templates/list` explicitly state
  `cacheScope: "public"` alongside `ttlMs` (SEP-2549) for the static
  per-binary resource catalogue.
- Retire the unpublished v0.0.60 release attempt by maintainer decision on
  2026-11-13. Preserve signed tag object
  `b28d529f8bae59bbe94bdd91d25ec50173c8702b` and its source unchanged.
  That source contains session-admission and blocking-work defects; its
  registry core dependency also retains the Unicode root-edit panic.
  The next publication is v0.0.61 with the fixed six-crate family after
  release gates and independent review. MCP intentionally has no v0.0.60
  registry publication; this is an approved lockstep-policy exception.
- Require rustix 1.1.6 for Unix filesystem operations, including downstream
  dependency resolution.
- Require tokio 1.53.3 so no release affected by RUSTSEC-2026-0386
  (`AsyncFd` I/O safety) can resolve, including in the fuzz crate.
- Drop the unused RUSTSEC-2026-0173 ignore from `osv-scanner.toml`;
  `proc-macro-error2` is not in the graph and `deny.toml` already
  dropped it.
- Pin and audit the MCP Inspector consumer at 2.14.0 with a committed npm
  lock. Check unpublished version branches against the audited core source
  while keeping registry publication checks separate.
- Preserve unsigned radix string keys during serialization. Escalate CST
  root shape changes to a full parse to preserve UTF-8 token boundaries.
- Core parsing now preserves anchor declaration order and clips only a
  final line break present in the input. These are breaking parse behavior
  corrections under the family's patch-version policy.
- Release dry runs guard signing and GitHub release creation. Version
  checks include every tracked Cargo lock.
- Execute documented stdio clients against the real six-tool catalogue.
  File demos use a private scratch root, verify preserved source and
  readback, and reject a failed server exit. Correct root, capability,
  timeout and benchmark guidance; require Python 3 for these examples.
- Prepare the next lockstep version for the ecosystem assurance work.
  Release dates and completed changes are recorded after verification.

### Fixed

- Retain the 22-byte leading-CR Unicode root-edit regression in the direct
  tools corpus and a real stdio session. The corrected core CST repair
  keeps wrapper bytes outside the edited tree; the session answers a
  subsequent parse after the edit.

### Security

- Bound outstanding blocking tool jobs to 64 per process across every
  handler and transport. Jobs retain capacity after timeout or client
  cancellation until work ends; excess work receives a readable busy
  result. Completion and panic release capacity.
- Serialize session capacity checks with SDK insertion for both creation
  and restoration. Concurrent requests can no longer admit extra sessions
  above the configured cap. Retain a deterministic race reproducer.
- Pin fuzz-workspace Tokio to patched 1.54.1 for RUSTSEC-2026-0386.
  The existing production Tokio version and reviewed SDK are retained.
- Audit nested lockfiles and fuzz HTTP header guards.
- Verify offline recovery and corrupted-cache refusal using the installed npm wrapper.

## [v0.0.60] - Retired, never published

The 2026-11-10 signed release attempt was retired on 2026-11-13.
The historical tag remains unchanged. The following entries describe that
attempt's source, not a published package.

### Changed

- Track published core `=0.0.60` and align all release metadata.
- Retain the reviewed MCP SDK 3.9.0 and fixed registry const-oid 0.10.3.
- Integrate Rustix 1.1.6 from Dependabot PR #148, retaining the existing
  trusted publisher and feature set. Both production and fuzz locks move.
- Bundle the declared MIT and Apache license files in the npm wrapper.
- Preserve runtime Rust source, Cargo features, API and Rust 1.89.0 support.

## [v0.0.59] - 2026-11-10

### Changed

- Track published core `=0.0.59` and reviewed MCP SDK 3.9.0.
- Use registry const-oid 0.10.3, including the merged overflow fix by
  Jaideep Pyne in RustCrypto/formats#2412. Reject over-u32 BER arcs without
  truncation, with the original inputs retained as regression tests.
- Complete SDK and crypto source reviews without a Git dependency,
  new exemption or broadened publisher trust. Rust 1.89.0 and the existing
  MCP public API, features and core no_std support are preserved.

## [v0.0.58] - 2026-10-16

### Changed

- Tracks `noyalib` 0.0.58 under the exact lockstep pin, so the core's
  0.0.58 fixes reach this crate unchanged; the core's CHANGELOG lists
  them.

### Changed: MSRV 1.88 to 1.89

- **The minimum supported Rust version is now 1.89.0** (was 1.88.0),
  in lockstep with noyalib v0.0.58. The raise has no toolchain reason;
  it puts the family on one floor with the maintainer's other Rust
  crates (noyalib ADR-0014). If you are pinned below 1.89, stay on
  v0.0.57. The MCP SDK alone needs 1.88.0, so this crate no longer
  sits above the rest of the family.
- **`scripts/verify-release-versions.sh` checks the MSRV.** Every
  statement of the floor (README, policies, rustdoc, CI) must match
  `rust-version`; each failed against the old statements.

### Dependencies

- tokio 1.53.2, from Dependabot #132. The maintainer's cargo-vet
  decision for it is recorded in `supply-chain/audits.toml`.
- `dtolnay/rust-toolchain` moves to `e2a55d2` in CI, from Dependabot
  #133.

## [v0.0.57] - 2026-10-09

### Changed

- Tracks `noyalib` 0.0.57 under the exact lockstep pin. The core's parse
  fixes reach this crate unchanged, including the breaking ones: `0X1F`
  and `0x-1` load as strings, folded scalars keep whitespace-only lines
  indented past their content, a control character in a comment is an
  error, empty lines after an escaped line break are line feeds, and
  `- &a\n- x` loads as two items.

## [v0.0.56] - 2026-10-08

### Fixed

- Describe unrestricted JSON output and nullable fields with portable
  schema objects. Preserve scalar, array, object, null and absent values.
- The npm wrapper publishes again. The v0.0.55 release built and
  attached every per-target archive, but the step that writes the
  wrapper's `digests.json` unpacked the Windows `.zip` with `tar`, which
  the Linux runner cannot read, so `@sebastienrousseau/noyalib-mcp`
  0.0.55 never reached npm. The step now uses `unzip` for it, lives in
  `pkg/npm-wrapper/scripts/write-digests.js`, and is tested against real
  `.tar.gz` and `.zip` archives for every target on each CI run.

### Changed

- Tracks `noyalib` 0.0.56 under the exact lockstep pin.

## [v0.0.55] - 2026-10-08

### Changed

- Tracks `noyalib` 0.0.55 under the exact lockstep pin.
- `noyalib_validate` asks the core for one violation past its cap of
  100 and no longer counts the rest, so a hostile document costs at
  most 101 violations. The `truncated` entry now reads "more than 100
  violations" instead of giving the total.

### Fixed

- `--transport sse` now refuses a request whose `Host` is not one the
  server answers to or whose `Origin` is not local (403), and a posted
  message that is not `application/json` (415). A web page that rebound
  its name to 127.0.0.1 could open the stream and call every tool.
  Streamable HTTP also refuses a non-local `Origin` now.
- `noyalib_set` and `noyalib_set_multidoc` keep the file's permission
  bits (and owner, where the process may set it). A 0600 file was left
  0644 and an executable lost its execute bits.
- The replacement file is created exclusively under a random name, so a
  file or symlink planted at the temp name is never opened. The old
  name was predictable and a planted symlink redirected the write.
- The file tools walk every path from an open handle on the root, one
  component at a time without following symlinks implicitly, and read
  and write relative to the directory the walk ends in. A directory
  swapped for a symlink between the root check and the open could
  redirect a read or a write outside the root. A symlink inside the
  root still works; one that leaves it is refused.
- A path outside the root draws one message, whether it exists, is
  missing or is unreadable, and no message names the absolute root.
- Paths are no longer converted to strings and back, so a non-UTF-8
  name cannot be reopened as a different, lossy look-alike.
- The file tools read only regular files no larger than the profile's
  document limit (1 MiB strict, 64 MiB standard), checked before
  reading, and do their file I/O on the blocking pool. A FIFO read per
  worker thread wedged the whole server, `ping` included, and a 4 GiB
  file was read into memory before any limit applied.
- `noyalib_set`, `noyalib_set_multidoc` and `noyalib_edit` refuse a
  replacement value over 256 KiB or nesting deeper than the profile's
  `max_depth`, counted before the value is parsed. One request with a
  100,000-deep `[[[...]]]` value overflowed the stack and killed the
  server.
- `noyalib_parse`, `noyalib_edit` and `noyalib_validate` refuse YAML
  text over the profile's document limit before parsing it, with the
  same message for all three.
- Error messages repeat at most 120 bytes of a client's path or value
  and give its length; a refused 40 KB value was echoed in full.
- The stateless tools run on the blocking pool too.
- `noyalib_validate` refuses a schema over 64 KiB before compiling it,
  lists at most 100 violations (and then says how many there were)
  with each message clipped, and every tool call that runs past 30
  seconds is answered with an error instead of holding the client.
- Without `--root`, the server refuses to start (exit 2) when its
  working directory is the filesystem root or the home directory. A
  client that spawns it from `/` gave the file tools the whole disk.
- The HTTP transports hold at most 64 sessions at once (`--max-sessions`
  sets it). A client could open sessions faster than they expire:
  20,000 were accepted. A session restored from a session store counts
  against the same limit.
- The `format_and_lint_yaml` prompt escapes its `file` argument
  (backticks, backslashes, control characters) and cuts it at 256
  characters, so it stays one quoted name instead of adding lines to
  the text the model reads as the user's.
- `SECURITY.md` described a stdio-only server that "never opens
  listening sockets" and caps message length before deserialising,
  neither of which was true. It now states the trust model as the code
  implements it: stdio by default, HTTP opt-in on loopback with its
  `Host`/`Origin` checks and no authentication, root confinement and
  its limits (hard links, JSON files), and every size and time cap.
- The npm wrapper runs nothing it cannot verify. It reads the archive
  name and the SHA-256 of the archive and of the binary from a
  `digests.json` inside the npm package, checks the archive before
  unpacking it and the binary after, re-checks the cached binary before
  every run, downloads over https only and follows redirects only to
  GitHub's release hosts (at most five). Without a digest for the
  platform it downloads nothing and names `cargo install` and the
  container instead. Before, it ran whatever the download produced and
  a cached binary unchecked, and the asset it asked for was never
  published, so it could not work for anyone.

### Changed (behaviour)

- `--profile` now applies to the CST tools too: `noyalib_get`,
  `noyalib_set`, `noyalib_set_multidoc` and `noyalib_edit` parse under
  the profile's rules and limits. Under the default strict profile a
  file with duplicate keys or odd indentation is refused where it was
  read last-wins before; `--profile standard` restores that.

### Added

- `edit_with_profile`, the `noyalib_edit` counterpart of
  `parse_with_profile`, `YamlServer::with_call_timeout`, and the
  constants `MAX_FRAGMENT_BYTES`, `MAX_SCHEMA_BYTES`, `MAX_VIOLATIONS`
  and `DEFAULT_CALL_TIMEOUT`.
- `--max-sessions <n>` for the HTTP transports.

## [v0.0.54] - 2026-10-07

### Added

- `--root DIR` confines the file tools to one directory.
- `--profile strict|standard` chooses the rules `noyalib_parse` and
  `noyalib_validate` apply.

### Changed

- Tracks `noyalib` 0.0.54 under the exact lockstep pin.
- The file tools (`noyalib_get`, `noyalib_set`, `noyalib_set_multidoc`)
  resolve every `file` argument against the server root, the working
  directory unless `--root` says otherwise, and refuse a path that lands
  outside it after symlinks are followed. A client that could reach the
  server could previously read or rewrite any YAML file the process
  could open.
- `noyalib_parse` and `noyalib_validate` parse under noyalib's strict
  YAML 1.2 profile by default, the one built for untrusted input:
  duplicate keys are an error instead of last-wins, only `true` and
  `false` are booleans, indentation must be even, and the tighter
  resource limits apply. Text the standard profile accepted may now be
  refused; start the server with `--profile standard` for the previous
  behaviour.
- The release gate refuses a tag while `deny.toml` allows any git source,
  next to its refusal of the pre-release `[patch]`, so cargo-deny can
  allow the core's branch during the iteration without that allowance
  reaching a release.

## [v0.0.53] - 2026-10-06

### Changed

- Lockstep release with noyalib core 0.0.53: the exact core pin moves to
  `=0.0.53`. No functional change in this crate beyond the version.

## [v0.0.52] - 2026-09-22

### Changed

- Tracks `noyalib` 0.0.52 under the exact lockstep pin.

## [v0.0.51] - 2026-09-22

### Changed

- Tracks `noyalib` 0.0.51 under the exact lockstep pin and aligns the server
  registry and container metadata with the release.

## [v0.0.50] - 2026-09-22

### Changed

- Tracks `noyalib` 0.0.50 under the exact lockstep pin and aligns the server
  registry and container metadata with the release.

## [v0.0.49] - 2026-09-22

### Changed

- Tracks `noyalib` 0.0.49 under the exact lockstep pin and aligns the server
  registry and container metadata with the release.

## [v0.0.48] - 2026-09-22

### Changed

- Tracks `noyalib` 0.0.48 under the exact lockstep pin and aligns the server
  registry and container metadata with the release.

## [v0.0.47] - 2026-09-21

### Changed

- Tracks `noyalib` 0.0.47 under the exact lockstep pin and aligns the server
  registry and container metadata with the release.

### Fixed

- Aligned MCP integration and YAML-suite fixtures with the core library's
  explicit single-document contract for `noyalib_get` and `noyalib_set`.

## [v0.0.46] - 2026-09-20

### Added

- **Three transports from one command line.** `noyalib-mcp` speaks
  stdio as before; `noyalib-mcp --transport streamable-http --host
  127.0.0.1 --port 8000` serves `/mcp`; `noyalib-mcp --transport sse
  --port 8001` serves the older HTTP+SSE transport at `/sse` and
  `/messages/`. `--version` and `--help` still do what they say. The
  transport layer is `src/transport.rs`, one file shared with the
  other Rust servers of the suite. See
  [ADR 0001](docs/adr/0001-three-transports-one-command-line.md).

- **Both current MCP revisions.** `2025-11-25` (`initialize`,
  `Mcp-Session-Id`) and `2026-07-28` (stateless, `server/discover`,
  per-request `_meta`, mirrored routing headers) on the one streamable
  HTTP endpoint, and over stdio. Older revisions back to `2024-11-05`
  are accepted from a client that asks for them.

- **Structured results and annotations.** Every tool declares an
  `outputSchema` and returns its answer as `structuredContent` beside
  the text; every tool carries behaviour annotations, and every
  argument an example. The library exposes the outputs as `GetOutput`,
  `SetOutput`, `SetMultidocOutput`, `ParseOutput`, `EditOutput` and
  `ValidateOutput`.

### Changed

- **Release and documentation baseline.** The crate and exact core dependency
  move to 0.0.46. The README now follows the ecosystem template, with the
  complete previous guide retained in `docs/README-REFERENCE.md`; comparison,
  benchmark-method, policy, and compliance pages join the manual.

- **The protocol is the official SDK's.** `rmcp` 3.4 replaces the
  hand-written JSON-RPC loop. The six tools are unchanged in name,
  arguments and descriptions; what changed is around them. A stdio
  client must now open with the handshake (or, in the stateless
  revision, name its protocol version in `_meta`) before its first
  request. A missing or mistyped argument is an `isError` result
  naming the field, rather than `-32602`. An unknown tool is an
  `isError` result naming the six that exist, for the same reason: the
  stateless HTTP revision carries `-32602` as an HTTP 400, which a
  model never reads. A file that cannot be read, YAML that does not
  parse and a path that does not exist are `isError` results too,
  carrying the same messages the error envelopes used to; the
  `noyalib://error-codes` resource now describes both kinds of
  failure.

- The crate depends on `rmcp`, `tokio`, `axum`, `schemars` and `uuid`.
  The minimum supported Rust version is **1.88**, the SDK's floor.

- `prompts/get` and `resources/read` are served through the SDK's
  routers; `resources/list` gains titles, and the tool descriptor
  resources mirror the live catalogue including the output schemas.

- The example drives a real session with the SDK's client over an
  in-memory pipe; the example scripts open with the handshake and call
  the tools by their real names.

### Removed

- `noyalib_mcp::handle_message`, `dispatch`, `error_str`,
  `HandleOutcome`, `Request`, `Response`, `ErrorResponse`,
  `ErrorObject`, `SUPPORTED_PROTOCOL_VERSIONS`,
  `LEGACY_PROTOCOL_VERSION`, `META_PROTOCOL_VERSION_KEY`,
  `UNSUPPORTED_PROTOCOL_VERSION`, and `tools::descriptors` /
  `tools::call`. The library is the six functions, their argument and
  output types, and `YamlServer`. The `fuzz_handle_message` and
  `fuzz_tool_call` targets are replaced by `tools`, which feeds the
  stateless functions directly.

## [v0.0.45] - 2026-09-18

### Changed

- Tracks `noyalib` 0.0.45. The core release fixes CST edit defects
  behind the `format` and `parse` operations this server exposes,
  including a leading comment anchoring on the wrong line. The fixes
  arrive via the version pin; no source change.

  See the core crate's `CHANGELOG.md` for the full release notes.

## [v0.0.44] - 2026-09-17

### Changed

- Tracks `noyalib` 0.0.44. The core release fixes a serializer defect
  that moved a struct's fields up a level when it was wrapped in
  `SpaceAfter` or `Commented`, producing valid YAML that meant something
  else — worth having in a server that writes YAML back to agents. The
  fix arrives via the version pin; no source change here.

  See the core crate's `CHANGELOG.md` for the full release notes.


## [v0.0.43] - 2026-09-08

### Changed

- Lockstep release with noyalib 0.0.43: a hardening pass on the
  VS Code extension publish step. No local code change unless listed
  below.

## [v0.0.42] - 2026-09-08

### Changed

- Lockstep release with noyalib 0.0.42: the VS Code extension
  gains a publish path. No local code change unless listed below.

## [v0.0.41] - 2026-09-07

### Changed

- Lockstep release with noyalib 0.0.41: the September GitHub
  Actions bumps, cherry-picked from Dependabot with authorship intact.
  No local code change unless listed below.

## [v0.0.40] - 2026-09-07

### Changed

- Lockstep release with noyalib 0.0.40: this crate is now
  registered on bestpractices.dev and passing at 100%, and the README
  carries its badge. No local code change unless listed below.

## [v0.0.39] - 2026-09-07

### Changed

- Lockstep release with noyalib 0.0.39: fifteen spec-torture
  documents and the three parser defects they found. No local code
  change unless listed below.

## [v0.0.38] - 2026-09-06

### Added

- **The ultra-complex fixture through `noyalib_parse`**
  (`tests/fixtures/ultra-complex/`) projects onto exactly its expected
  JSON. The README names and links the official yaml-test-suite.

### Changed

- Lockstep release with noyalib 0.0.38: the Scorecard pinned-dependency
  fixes across the family. No local code change unless listed below.

### Fixed

- **The release no longer runs `npm install -g npm@latest`.** It asserts
  that the runner's npm already supports OIDC trusted publishing
  (npm 11.5.1 or newer) and fails otherwise. Scorecard reported the
  upgrade as an unpinned dependency (alert #14).

## [v0.0.37] - 2026-09-06

### Changed

- Lockstep release with noyalib 0.0.37: the line opened for the
  noyalib-wasm npm package gate repair (its 0.0.36 npm publish failed
  inside the gate under npm 12). No local code change unless listed
  below.

## [v0.0.36] - 2026-09-06

### Changed

- Lockstep release with noyalib 0.0.36: stream parse errors located in
  the stream (core #408) and jsonschema 0.53 (core #405). No local code
  change unless listed below.

## [v0.0.35] - 2026-09-06

### Changed

- Lockstep release with noyalib 0.0.35: the 10/10 programme (formal
  budget proofs, a wasip2 build, scorecard hardening, the cookbook) and
  the family gaps closed in this cycle. No local code change unless
  listed below.

### Added

- Three stateless tools that take content in the request and touch
  nothing on disk, the shape the 2026-07-28 MCP specification's
  stateless deployments want: `noyalib_parse` (YAML text to its JSON
  data model, streams as arrays), `noyalib_edit` (set a value in the
  given text losslessly and return the whole text) and
  `noyalib_validate` (parse check with line and column, or JSON Schema
  violations with their paths). The file-bound tools are unchanged.

## [v0.0.34] - 2026-09-05

### Changed

- Lockstep release with noyalib 0.0.34: property tests for the emitter
  and path grammar, structure-aware and alloc-only fuzzing, the
  `arbitrary` feature, and an unterminated-verbatim-tag parser fix
  (core #396). No local code change unless listed below.
- yaml-test-suite conformance gate: `tests/yaml_test_suite.rs` drives all
  406 official cases through this crate's own entry point and CI runs it
  via the family's shared `yaml-test-suite` workflow, so the surface
  cannot drift from the core (which passes 406/406).

### Fixed

- `noyalib_get` on a key whose value is empty (`key:` with nothing
  after it, an implicit null) returns the empty source slice instead
  of a "path not found" error; a missing key still errors. Found by
  driving the yaml-test-suite through the server (case 7W2P).

## [v0.0.33] - 2026-09-05

### Changed

- Repository hygiene for the family standard: the community files
  (code of conduct, governance, support, agent invariants, citation),
  `docs/ARCHITECTURE.md`, a rendered manual deployed to Pages, and a
  seed corpus replayed by CI on every push for the fuzz targets.
- Lockstep release with noyalib 0.0.33: bracket-quoted path segments
  (core #389), located duplicate-key errors (core #393), and serializer
  fixes for tag-like keys, non-printable characters, and block scalars
  (core #381, #391, #392). No local code change.

## [v0.0.32] - 2026-09-03

### Changed

- Lockstep release with noyalib 0.0.32: block sequence spans report
  their full extent (core #375). No local behaviour change.

## [v0.0.31] - 2026-09-03

### Changed

- **Repository layout, Phase 1 of the family structure plan**:
  `doc/` renamed to `docs/`, `DEVELOPMENT.md` added as the developer
  entry point, `.editorconfig` / `.markdownlint.yaml` /
  `.codespellrc` land with a per-push `docs-lint` CI gate consuming
  the core repo's shared-docs-lint.yml.

## [v0.0.30] - 2026-09-02

### Changed

- Lockstep release with noyalib 0.0.30 (exact serde_yaml location
  parity: tagged/anchored node spans anchor at their properties;
  the `custom-explicit-tag` contract case now pins `1:8:7`). No
  satellite-local changes.

## [v0.0.29] - 2026-09-01

### Added

- **CycloneDX SBOM in the release pipeline** (mirrors the core
  repo). Releases now emit a machine-readable CycloneDX 1.5
  `SBOM.cdx.json` — attested, sigstore-signed, optionally
  GPG-signed, and attached to the GitHub Release — alongside the
  human-readable `SBOM.txt`, which was never a machine-readable
  SBOM format.

- **Dual-era protocol support — rebased on MCP 2026-07-28.** The
  server now implements the stateless revision alongside the
  handshake era: `server/discover` (a MUST, and the stdio
  backward-compatibility probe) advertises
  `supportedVersions: ["2026-07-28", "2025-06-18"]`; a per-request
  `_meta` `io.modelcontextprotocol/protocolVersion` is honoured,
  with an unsupported one answered by
  `UnsupportedProtocolVersionError` (`-32022`, carrying the
  `supported`/`requested` detail); every result is stamped
  `resultType: "complete"` plus the server's identity in `_meta`;
  and the cacheable results (`tools/list`, `prompts/list`,
  `resources/list`, `resources/templates/list`, `resources/read`)
  carry the required `ttlMs`/`cacheScope` fields. Legacy clients
  are unaffected: `initialize`, `notifications/initialized` and
  `ping` behave as before, and the extra result fields are ignored
  by 2025-06-18 hosts.

### Fixed

- **A GPG-less release could not publish.** The release asset list
  relied on `nullglob` to drop the `.asc` entries when GPG signing
  is skipped, but `artifacts/SBOM.txt.asc` was a literal path, so
  `gh release create` failed on the missing file for any fork
  without the signing key. Real globs now (mirrors the core fix).

- **`initialize` now negotiates instead of dictating.** The reply
  hard-coded `protocolVersion: "2025-06-18"` and ignored the
  client's requested version; per the 2025-06-18 negotiation rules
  it now echoes a supported requested version and answers with
  `2025-06-18` otherwise.
- **The MCP conformance workflow never ran.** `mcp-inspect.yml`'s
  path filters named monorepo paths (`crates/noyalib-mcp/**`) that
  do not exist in this standalone repo, so no push or PR ever
  triggered it. Filters now match the real layout, and the
  workflow accepts `workflow_dispatch`.
- **Documentation drift.** README, `docs/tools-reference.md`,
  `docs/agent-integration.md` and the three `examples/*.sh`
  handshakes advertised `2024-11-05` — a revision the server never
  actually negotiated; the crate docs said "two tools" (there are
  three) and an MSRV of 1.75.0 (the manifest says 1.86.0);
  `glama.json` spelled the licence `Apache-2.0 OR MIT` where every
  other manifest says `MIT OR Apache-2.0`.

## [v0.0.28] - 2026-08-23

Lockstep release with the `noyalib` core. No changes in this crate; the
version moves so the `=0.0.28` pin resolves.

The core ships two correctness fixes around implicit nulls — inserting
over one appended a duplicate key, and a `:` at end of input was not
read as a value indicator. See the core's `CHANGELOG.md` for detail.

## [v0.0.27] - 2026-08-21

Lockstep release with `noyalib` 0.0.27. No behaviour change in this
crate, but the core carries one worth reading: only a **plain** `<<`
scalar is a merge key now — a quoted `"<<"`, and an alias resolving to
the string `<<`, are ordinary keys. A document relying on either
spelling to merge will stop merging, silently. See the core's
`CHANGELOG.md` for that and for @mathstuf's alias-resolution fix.

### Changed

- `noyalib` dependency pin `=0.0.26` -> `=0.0.27`, with both the
  `noyalib` and the self `cargo-vet` exemptions moved alongside it.
- Crate version -> 0.0.27.
- Lockfile refreshed against the published core; only `noyalib` moved.
- Server descriptors follow the bump: `server.json`, `glama.json` and the
  npm wrapper `package.json`, including the ghcr image tags.

## [v0.0.26] - 2026-08-20

Lockstep release with `noyalib` 0.0.26. No behaviour change in this
crate — see the core's `CHANGELOG.md` for @zoosky's wrapped-flow fix
(#294 / #296): a flow member alone on its line now takes the line with
it, so removing from a collection wrapped one member per line no longer
leaves a whitespace-only line behind.

### Changed

- `noyalib` dependency pin `=0.0.25` -> `=0.0.26`, with the matching
  `cargo-vet` exemption moved alongside it.
- Crate version -> 0.0.26.
- Lockfile refreshed against the published core; only `noyalib` moved.
- Server descriptors follow the bump: `server.json`, `glama.json` and the
  npm wrapper `package.json`, including the
  `ghcr.io/sebastienrousseau/noyalib-mcp` image tags.

## [v0.0.25] - 2026-08-20

Lockstep release with `noyalib` 0.0.25. No behaviour change in this
crate — see the core's `CHANGELOG.md` for the four CST editor fixes
contributed by @zoosky (#283, #285, #288, #290), `remove` refusing an
alias-valued entry instead of silently doing nothing, and the
differential-fuzz invariant correction.

### Changed

- `noyalib` dependency pin `=0.0.24` -> `=0.0.25`, with the matching
  `cargo-vet` exemption moved alongside it.
- Crate version -> 0.0.25.
- Lockfile refreshed against the published core; only `noyalib` moved.
- Server descriptors pinned to the release: `server.json`, `glama.json`
  and the npm wrapper `package.json`, including the
  `ghcr.io/sebastienrousseau/noyalib-mcp` image tags.

## [v0.0.24] - 2026-08-19

Lockstep release with `noyalib` 0.0.24. No behaviour change in this
crate — see the core's `CHANGELOG.md`: `remove` now takes a sole entry's
head comment with it (#280), plus a dependency consolidation.

### Changed

- `noyalib` dependency pin `=0.0.23` -> `=0.0.24`, with the matching
  `cargo-vet` exemption moved alongside it.
- Crate version -> 0.0.24.
- Lockfile refreshed against the published core; only `noyalib` moved.
- `server.json`, `glama.json` (version **and** ghcr image tag) and the npm
  wrapper follow the bump.

### Fixed

- Release assets now include the detached `.asc` signatures. The signing
  step produced them and `upload-artifact` carried them, but the
  `gh release create` call named every asset explicitly and omitted
  them, so they never reached the release. noyalib v0.0.24 shipped
  without signatures for this reason; the list is now a `nullglob`
  array, so the entries disappear when signing is skipped rather than
  failing the release.

## [v0.0.23] - 2026-08-16

Lockstep release with `noyalib` 0.0.23. No behaviour change in this
crate — see the core's `CHANGELOG.md` for what 0.0.23 carries: `remove`
extended to flow members and sole entries (closing #221), and
`swap_items` / `move_item` exchanging whole entries so comments travel
with the item they document (#269).

### Changed

- `noyalib` dependency pin `=0.0.22` -> `=0.0.23`, with the matching
  `cargo-vet` exemption moved alongside it.
- Crate version -> 0.0.23.
- Lockfile refreshed against the published core. Only `noyalib` moved —
  no new transitive dependencies, and no broad `cargo update`.

### Fixed

- Registry manifests and the npm wrapper follow the bump: `server.json`
  and `glama.json` carry both the version **and** the ghcr image tag, and
  `pkg/npm-wrapper/package.json` matches. The release `validate` job
  requires all three to agree with the tag.

## [v0.0.22] - 2026-08-13

Lockstep release with `noyalib` 0.0.22. No behaviour change in the server
itself — see the core's `CHANGELOG.md` for what 0.0.22 carries (CRLF-aware
CST splices, #261).

**On the version jump.** The published sequence for this crate goes
`0.0.18 → 0.0.22`. `0.0.19` was prepared on a release branch but never
tagged or published; `0.0.20` and `0.0.21` were core-only releases that
the satellites did not follow. Lockstep resumes here.

### Fixed

- **Registry manifests were internally inconsistent.** `server.json` and
  `glama.json` carried `"version": "0.0.18"` while the ghcr image they
  pointed at was still tagged `0.0.17` — the v0.0.18 manifest bump moved
  the version field and not the image reference. Anyone resolving the
  server through the MCP registry or Glama got the previous image. Both
  now read `0.0.22`, and the release `validate` job's requirement that all
  three agree with the tag is satisfied by construction.
- **`pkg/npm-wrapper/package.json` had drifted to `0.0.15`** — seven
  releases behind — so `npx @sebastienrousseau/noyalib-mcp` advertised a
  stale version. Now `0.0.22`.

### Changed

- `noyalib` dependency pin `=0.0.18` → `=0.0.22`, with the matching
  `cargo-vet` exemption moved alongside it.
- Crate version → 0.0.22.

### Security

- **SHA-pinned the last floating GitHub Actions.** `publish-mcp.yml` and
  `mcp-inspect.yml` were the only workflows here still referencing mutable
  tags (`actions/checkout@v7`, `docker/build-push-action@v7`, …), so a
  retagged action would have executed with ghcr push and `id-token`
  rights. All eight now pin to the same commit SHAs `release.yml` already
  used, so no new action versions are introduced. OpenSSF Scorecard
  *Pinned-Dependencies*.

  `dtolnay/rust-toolchain` resolves its toolchain from the ref name, so
  the SHA pin carries an explicit `toolchain: stable` — matching how
  `release.yml` already invokes it.

- **Narrowed workflow-level token scope.** `publish-mcp.yml` granted
  `id-token: write` and `packages: write` at the workflow level. Its single
  job re-declares both, so the top level is now `contents: read` and the
  elevated scopes no longer extend to any job added later. OpenSSF
  Scorecard *Token-Permissions*.

- Dropped the stale `RUSTSEC-2026-0173` ignore from `deny.toml`.
  `cargo-deny` reported it as `advisory-not-detected`: `proc-macro-error2`
  is not in this crate's graph on any platform, because it reaches
  `noyalib` only through the optional `validator` feature, which this
  crate does not enable.

---

## Earlier releases

This file starts at `v0.0.22`. `noyalib-mcp` split out of the `noyalib`
monorepo at **v0.0.13** ([ADR-0005](https://github.com/sebastienrousseau/noyalib/blob/main/docs/adr/0005-workspace-split.md))
and released `v0.0.13` through `v0.0.18` without a crate-local changelog.
Those releases are documented in:

- the core's [`CHANGELOG.md`](https://github.com/sebastienrousseau/noyalib/blob/main/CHANGELOG.md),
  which carries the release-wide notes for every lockstep version, and
- this repository's [releases](https://github.com/sebastienrousseau/noyalib-mcp/releases)
  and tags.

They are deliberately not backfilled here rather than reconstructed after
the fact.
