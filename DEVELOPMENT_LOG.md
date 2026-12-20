# DEVELOPMENT_LOG.md — Universal Sync Bridge

This log records completed work, decisions, blockers, and handoffs. Read it before starting work.

## Entries

### 2026-12-19 — Foundation phase started (first pass, superseded)

- **What was done:** Inspected repository. License is MPL-2.0. README contained only the title. Created initial foundation documents: PROJECT_BIBLE.md, AGENTS.md, TASKS.md, DEVELOPMENT_LOG.md, CONTRIBUTING.md. Opened PR #1.
- **Decisions:** Ratified a simplified set of constraints (Rust core, Flutter/Dart, desktop first, encryption, user-controlled storage, no deletion without backups, preview and rollback).
- **Blockers:** None.
- **Next steps:** None. This pass was based on an incomplete understanding.
- **Status:** Superseded by the second pass below. PR #1 closed as historical reference.

### 2026-12-19 — Foundation phase revised from authoritative plan

- **What was done:** Read the full authoritative plan (`Universal Sync Bridge Final Plan.md`). Compared it against the existing (PR #1) documents and identified oversimplifications and missing scope. Replaced all five foundation documents with a corrected set that preserves the full plan: fallback ladder, sync contract, architecture layers, storage and sync design, security and keys, platforms and technology, UI rules, licence/funding/legal, known limits, build order, final decisions, and open decisions.
- **Decisions:** Fixed decisions are recorded in PROJECT_BIBLE.md section 14 (Final decisions). Unresolved decisions are recorded in section 15 (Still open) and as tasks in TASKS.md Phase 0.
- **Differences from PR #1:** PR #1 reduced storage to "user-controlled", omitted the fallback ladder, sync contract, profiles/connectors/translators, platform details, UI requirements, licence/funding/legal, known limits, build order, and open decisions. The new documents restore all of these.
- **Blockers:** None.
- **Next steps:** Review the revised documents. Then begin Phase 0 tasks (Rust workspace, Flutter skeleton, CI, binding contract, profile format).
- **Verified:** Documents created and checked for internal consistency against the plan. No code or tests exist yet, so no tests were run.
- **PR:** New pull request to be opened against main from a fresh branch. PR #1 kept as historical reference.

### 2026-12-19 — Foundation correction pass on PR #2

- **What was done:** Final correction pass on `docs/foundation-revision`. TASKS.md: marked T0.1 as completed with the correct checkbox; moved lawyer review (T0.11) to a pre-release section so it no longer blocks engineering; added security-design task T1.3 before encryption (T1.4) with explicit dependencies. AGENTS.md: added multi-agent collaboration rules (single accountable owner, isolated branches, no simultaneous edits, required task ID/scope/acceptance criteria/test requirements, independent review for security-sensitive changes, no self-merge). PROJECT_BIBLE.md: added security-design prerequisite before encryption implementation (threat model, key generation/derivation, enrollment/revocation/recovery/rotation, metadata protection, established libraries only, no custom crypto protocol, independent review); reworded privacy-law statement to not imply obligations are automatically small. DEVELOPMENT_LOG.md: recorded these corrections.
- **Decisions:** Lawyer review stays a pre-public-release requirement. Security design must precede encryption implementation.
- **Blockers:** None.
- **Next steps:** Review and merge PR #2 if approved. Then begin Phase 0 engineering tasks.
- **Verified:** Document edits only. No code or tests exist yet, so no tests were run.
- **PR:** PR #2 updated on branch `docs/foundation-revision`. Not merged.

### 2026-12-20 — T0.2 Rust workspace skeleton

- **What was done:** Created Rust workspace skeleton. Root `Cargo.toml` (workspace, resolver 2) with `crates/*` members. Crate `crates/usb-core` (lib, `usb_core`) with module skeletons for `change_log`, `snapshot`, `encryption`, `storage`, `conflict`, `version_history`, plus a `VERSION` constant and one unit test. Added `.gitignore` for Rust/Flutter/IDE/secrets. Branch: `feat/rust-workspace-skeleton`.
- **Decisions:** Modules are empty placeholders until their T1.x tasks are implemented. Shared dependencies will be added to `[workspace.dependencies]` as needed. `thiserror` removed until first use to keep CI warning-free.
- **Blockers:** None.
- **Next steps:** T0.3 Flutter app skeleton; T0.4 CI configuration.
- **Verified:** `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (1 passed), and `cargo fmt --check` all pass. Rust 1.100.1 (stable).
