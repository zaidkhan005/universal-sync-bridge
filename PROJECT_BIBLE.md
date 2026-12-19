# Project Bible — Universal Sync Bridge

## 1. Project Identity

- **Name:** Universal Sync Bridge
- **Repository:** `zaidkhan005/universal-sync-bridge`
- **License:** Mozilla Public License 2.0 (MPL-2.0)
- **Status:** Foundation phase. No sync functionality implemented yet.

## 2. Vision

Universal Sync Bridge is a cross-platform synchronization tool. It lets a user keep files and data in sync across their own devices and chosen storage. The user stays in control of where data lives. Sync is safe: every change can be previewed and rolled back. Nothing is deleted without a recoverable backup.

The product is built to be trustworthy first. Features come after safety.

## 3. Core Principles

1. **User control.** The user chooses storage locations and sync targets.
2. **End-to-end encryption.** Data is encrypted before it leaves the device. Only the user holds keys.
3. **No silent deletion.** Deletion requires a recoverable backup.
4. **Preview before apply.** Every sync shows what will change before it happens.
5. **Rollback always.** Every sync can be undone.
6. **Reversibility.** All changes must be reversible by design.
7. **Honesty.** Never claim a test passed or a feature works unless verified.
8. **Safety first.** No secrets in code. No direct pushes to main. No destructive operations without recovery.

## 4. Technical Decisions

| Area | Decision | Rationale |
|------|----------|-----------|
| Core engine | Rust | Performance, memory safety, cross-platform |
| User interface | Flutter / Dart | Single codebase for desktop and mobile |
| Platform priority | Desktop, then Android, then iOS | Desktop first for development and testing |
| Encryption | End-to-end, client-side | User holds keys, no server trust |
| Storage | User-controlled | User owns their data |
| License | MPL-2.0 | Permissive with file-level copyleft |

## 5. Architecture (High Level)

The system has two layers:

- **Core engine (Rust):** Handles sync logic, encryption, storage access, preview, rollback, and backup. Exposed to the UI through a stable interface (FFI / bindings).
- **Interface (Flutter/Dart):** Renders the UI, collects user input, and calls the core engine. Contains no sync logic of its own.

Rules:

- The core engine is the single source of truth for sync state.
- The UI never performs file or crypto operations directly.
- All cross-layer calls go through the defined binding layer.
- The binding layer is versioned and tested.

## 6. Security Model

- Encryption keys are generated and stored on the user's device.
- Data is encrypted before transfer or storage.
- No plaintext leaves the device.
- Secrets and credentials never enter the repository.
- Configuration that contains secrets lives in environment variables or a secure store, never in source.

## 7. Data Safety Model

- Deletion is never permanent on first action. A recoverable backup is created first.
- Every sync produces a preview (list of creates, updates, deletes, conflicts).
- Every sync can be rolled back to the prior state.
- Backups are retained per a documented retention policy (to be defined).
- Conflicts are surfaced to the user, never auto-resolved silently.

## 8. Platform Roadmap

1. **Phase 0 — Foundation (current).** Repository structure, docs, standards, CI skeleton.
2. **Phase 1 — Desktop core.** Rust engine builds on desktop. Basic FFI to Flutter desktop app. Read-only preview of a sync plan.
3. **Phase 2 — Desktop sync.** Apply sync with backup and rollback on desktop.
4. **Phase 3 — Android.** Port and test on Android.
5. **Phase 4 — iOS.** Port and test on iOS.
6. **Phase 5 — Hardening.** Security review, performance, accessibility, release.

## 9. Development Roadmap (High Level)

- [ ] Repository foundation and documentation (this phase)
- [ ] Rust workspace and crate skeleton
- [ ] Flutter app skeleton
- [ ] Binding layer between Rust and Dart
- [ ] Core sync engine (plan, apply, rollback)
- [ ] Encryption module
- [ ] Backup module
- [ ] Preview UI
- [ ] Conflict handling
- [ ] Platform builds (desktop, Android, iOS)
- [ ] Testing and verification
- [ ] Release

## 10. Non-Goals (For Now)

- No cloud-hosted sync service operated by us.
- No account system or user login.
- No telemetry without explicit opt-in.
- No automatic conflict resolution without user consent.

## 11. Open Questions

- Exact storage backends to support first.
- Retention period for backups.
- Conflict resolution UX details.
- Packaging and distribution method per platform.

These are tracked in TASKS.md.
