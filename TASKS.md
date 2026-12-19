# TASKS.md — Universal Sync Bridge Backlog

Status values: `todo`, `in progress`, `done`, `blocked`.

Tasks are independent where possible. Each task should be small and reversible.

Source of truth: `PROJECT_BIBLE.md` (derived from `Universal Sync Bridge Final Plan.md`).

## Phase 0 — Foundation (current)

- [x] T0.1 `done` — Create corrected foundation documents reflecting the full plan (PROJECT_BIBLE, AGENTS, TASKS, DEVELOPMENT_LOG, CONTRIBUTING). *(this change)*
- [ ] T0.2 `todo` — Set up Rust workspace skeleton (`Cargo.toml`, crate layout).
- [ ] T0.3 `todo` — Set up Flutter app skeleton.
- [ ] T0.4 `todo` — Add CI configuration (format, lint, test for Rust and Dart).
- [ ] T0.5 `todo` — Define binding layer contract document (Rust <-> Dart).
- [ ] T0.6 `todo` — Define profile and recipe format specification.
- [ ] T0.7 `todo` — Define backup retention policy.
- [ ] T0.8 `todo` — Decide the three prototype apps.
- [ ] T0.9 `todo` — Decide the project name (before Google OAuth verification).
- [ ] T0.10 `todo` — Decide whether to adopt a contributor agreement.

## Phase 1 — Core engine

- [ ] T1.1 `todo` — Change log (append-only per device).
- [ ] T1.2 `todo` — Snapshots and index file.
- [ ] T1.3 `todo` — Security design document (prerequisite for T1.4). Must include: threat model; key generation; key derivation; device enrollment; device revocation; recovery; key rotation; metadata protection; lost-device handling. Must require established cryptographic libraries and independent review. No custom cryptographic protocol.
- [ ] T1.4 `todo` — Encryption module (encrypt before upload, keys in OS keystore). *(depends on T1.3 security design approved)*
- [ ] T1.5 `todo` — Storage adapter interface (upload, download, list, delete, rename).
- [ ] T1.6 `todo` — Content-hash chunking (de-dup, delta uploads, resumable).
- [ ] T1.7 `todo` — Conflict handling framework (per profile: LWW, three-way merge, per-field/CRDT, visible conflict copies).
- [ ] T1.8 `todo` — Version history and rollback.
- [ ] T1.9 `todo` — Device enrollment via QR code. *(depends on T1.3 security design decisions for enrollment)*
- [ ] T1.10 `todo` — Printable recovery key at setup. *(depends on T1.3 security design decisions for recovery)*

## Phase 2 — Connector framework

- [ ] T2.1 `todo` — Folder watcher connector.
- [ ] T2.2 `todo` — WebDAV server connector.
- [ ] T2.3 `todo` — S3 endpoint connector.
- [ ] T2.4 `todo` — Standard protocols: CalDAV, CardDAV, KOSync.
- [ ] T2.5 `todo` — Official API / OAuth connector.
- [ ] T2.6 `todo` — Export/import automation (recorded recipes).
- [ ] T2.7 `todo` — Handoff sync (pull before open, push after close/sleep).

## Phase 3 — Profile and recipe format

- [ ] T3.1 `todo` — Declarative profile format (data paths, ignore rules, connector, schema hints, recipes, support level).
- [ ] T3.2 `todo` — Profile validator.
- [ ] T3.3 `todo` — Support levels: Verified, Community, Experimental (Experimental = dry-run only).
- [ ] T3.4 `todo` — Translators: canonical formats per data type, keeping originals.

## Phase 4 — Safety layer

- [ ] T4.1 `todo` — Version history UI (restore and undo).
- [ ] T4.2 `todo` — Dry-run (preview) for every sync.
- [ ] T4.3 `todo` — Automatic backup before first write and before any merge.
- [ ] T4.4 `todo` — No deletion without recoverable copy.
- [ ] T4.5 `todo` — User notification when something could not sync, and why.

## Phase 5 — Experience layer and desktop app

- [ ] T5.1 `todo` — Three main screens: My Apps, Where Your Data Lives, History.
- [ ] T5.2 `todo` — Plain-language UI (no WebDAV/SQLite/log unless Advanced).
- [ ] T5.3 `todo` — Setup in about two minutes (auto-choose method, sign-in buttons, NAS discovery).
- [ ] T5.4 `todo` — QR device add.
- [ ] T5.5 `todo` — Visible safety: Undo last sync button, Synced/Syncing/Needs attention icons.
- [ ] T5.6 `todo` — Errors with a fix button, not an error code.
- [ ] T5.7 `todo` — Guided permission steps with screenshots.
- [ ] T5.8 `todo` — Accessibility: screen reader, large text, community translations.
- [ ] T5.9 `todo` — Real-user testing with non-technical people before major releases.
- [ ] T5.10 `todo` — Desktop full agent: folder watching, launch wrappers, filesystem snapshots for locked files.

## Phase 6 — More connectors, merge, and mobile

- [ ] T6.1 `todo` — SQLite record-level merge where schema is known.
- [ ] T6.2 `todo` — LAN peer-to-peer fast path (cloud as backup/fallback).
- [ ] T6.3 `todo` — Optional mirroring to a second storage location.
- [ ] T6.4 `todo` — Adaptive polling with exponential backoff and batched writes.
- [ ] T6.5 `todo` — Change notifications where supported (e.g. Drive Changes API).
- [ ] T6.6 `todo` — Android: SAF folders, foreground service/WorkManager, optional Shizuku/wireless ADB, Accessibility recipes.
- [ ] T6.7 `todo` — iOS: File Provider extension, Files locations, share sheet, Shortcuts automations. Desktop/Android as hub for snapshot-level apps.

## Phase 7 — Registry and tooling

- [ ] T7.1 `todo` — Profile registry (public Git repo, static hosting, CC0 data).
- [ ] T7.2 `todo` — Record-a-recipe mode.
- [ ] T7.3 `todo` — AI-assisted profile wizard.
- [ ] T7.4 `todo` — Compatibility directory (rate how sync-friendly apps are).
- [ ] T7.5 `todo` — Migration helper to open alternatives.
- [ ] T7.6 `todo` — Health dashboard and safe mode (backup only) when a profile breaks.
- [ ] T7.7 `todo` — Automated test harness for profiles.
- [ ] T7.8 `todo` — Step-by-step self-checks for recipes.

## Phase 8 — Prototype (run early)

- [ ] T8.1 `todo` — Prototype with rclone plus simple scripts.
- [ ] T8.2 `todo` — Test with three very different real apps for about a month.
- [ ] T8.3 `todo` — Record what actually hurts before committing to the full build.

## Storage specifics

- [ ] T9.1 `todo` — Google Drive: narrow `drive.appdata` scope, allow user-supplied API credentials, complete OAuth verification before public release. Check current rules and per-project quotas.

## Known limits (not tasks, but constraints)

- Simultaneous edits in snapshot-level apps need a version choice.
- Opaque iOS apps stay at snapshot level.
- No live sync with vendor-cloud-only apps.
- Quality differs between apps; honesty via sync levels.

## Pre-release (legal) — required before public release, not a blocker to engineering

- [ ] T0.11 `todo` — Get lawyer review of licence, privacy policy and launch plan.
