# TASKS.md — Universal Sync Bridge Backlog

Status values: `todo`, `in progress`, `done`, `blocked`.

Tasks are independent where possible. Each task should be small and reversible.

## Phase 0 — Foundation

- [ ] T0.1 `todo` — Create repository foundation docs (PROJECT_BIBLE, AGENTS, TASKS, DEVELOPMENT_LOG, CONTRIBUTING). *(this change)*
- [ ] T0.2 `todo` — Set up Rust workspace skeleton (`Cargo.toml`, crate layout).
- [ ] T0.3 `todo` — Set up Flutter app skeleton.
- [ ] T0.4 `todo` — Add CI configuration (format, lint, test for Rust and Dart).
- [ ] T0.5 `todo` — Define binding layer contract document (Rust <-> Dart).
- [ ] T0.6 `todo` — Define backup retention policy.

## Phase 1 — Desktop Core

- [ ] T1.1 `todo` — Rust core crate compiles on desktop.
- [ ] T1.2 `todo` — FFI/bindings connect Rust core to Flutter desktop app.
- [ ] T1.3 `todo` — Read-only sync plan (preview of changes without applying).
- [ ] T1.4 `todo` — Encryption module skeleton (key generation, encrypt/decrypt).
- [ ] T1.5 `todo` — Storage adapter interface (local filesystem first).

## Phase 2 — Desktop Sync

- [ ] T2.1 `todo` — Apply sync changes with backup creation.
- [ ] T2.2 `todo` — Rollback of a completed sync.
- [ ] T2.3 `todo` — Conflict detection and surfacing.
- [ ] T2.4 `todo` — Preview UI for sync plan.
- [ ] T2.5 `todo` — Backup retention and cleanup.

## Phase 3 — Android

- [ ] T3.1 `todo` — Build Rust core for Android.
- [ ] T3.2 `todo` — Flutter app runs on Android.
- [ ] T3.3 `todo` — End-to-end sync test on Android.

## Phase 4 — iOS

- [ ] T4.1 `todo` — Build Rust core for iOS.
- [ ] T4.2 `todo` — Flutter app runs on iOS.
- [ ] T4.3 `todo` — End-to-end sync test on iOS.

## Phase 5 — Hardening

- [ ] T5.1 `todo` — Security review of encryption and key handling.
- [ ] T5.2 `todo` — Performance benchmarks for sync.
- [ ] T5.3 `todo` — Accessibility review of UI.
- [ ] T5.4 `todo` — Release packaging per platform.

## Open Questions (not tasks yet)

- Which storage backends to support first.
- Backup retention period.
- Conflict resolution UX details.
- Packaging and distribution method per platform.
