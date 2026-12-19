# AGENTS.md — Universal Sync Bridge

## 1. Purpose

This file defines how agents (human or automated) work on this repository. It covers coding standards, responsibilities, collaboration rules, and safety requirements. All contributors must follow it.

## 2. Roles

- **Core engineer (Rust):** Owns the Rust core engine, encryption, storage access, sync logic, preview, rollback, backup.
- **UI engineer (Flutter/Dart):** Owns the Flutter app, screens, state management, and calls to the binding layer.
- **Binding maintainer:** Owns the interface between Rust and Dart. Keeps it stable and versioned.
- **Reviewer:** Reviews pull requests for correctness, safety, and standards.
- **Docs maintainer:** Keeps PROJECT_BIBLE, TASKS, DEVELOPMENT_LOG, and CONTRIBUTING current.

An agent may hold more than one role, but must state which role it acts in when making a change.

## 3. Coding Standards

### Rust

- Format with `rustfmt`. Lint with `clippy` (no warnings allowed in CI).
- No `unwrap()` or `expect()` in production paths. Handle errors explicitly.
- No secrets or credentials in source, tests, or logs.
- Public APIs are documented with rustdoc.
- Errors are typed (use `thiserror` or equivalent). Do not use stringly-typed errors.
- All I/O is fallible and handled.
- No blocking calls on async runtimes without justification.

### Dart / Flutter

- Format with `dart format`. Lint with `flutter analyze` (no issues in CI).
- No business logic in widgets. Logic lives in controllers/services.
- No direct file or crypto operations in the UI layer.
- Null safety enforced.
- Public APIs documented with dartdoc.

### General

- One logical change per commit.
- Commit messages use imperative mood and explain why.
- No generated or build artifacts committed.
- No commented-out code in merged changes.

## 4. Collaboration Rules

- Work on a feature branch. Never commit directly to `main`.
- Open a pull request for every change. Get review before merge.
- Keep changes small and reversible.
- Update TASKS.md when a task changes state.
- Update DEVELOPMENT_LOG.md when work completes or a blocker appears.
- If a task is unclear, ask before coding. Do not guess requirements.

## 5. Safety Requirements

- Never commit secrets, tokens, passwords, or private keys.
- Never push directly to `main`.
- Never delete data without a recoverable backup.
- Never auto-resolve conflicts without user consent.
- Never claim a test passed unless it was actually run and passed.
- Never claim functionality works unless verified by running it.
- Keep all changes reversible. Prefer additive changes.

## 6. Testing Expectations

- Every code change has tests where practical.
- Tests must be run before a pull request is opened.
- A failing test blocks merge.
- Do not fabricate test results. If a test could not run, say so.

## 7. Definition of Done

A task is done when:

- Code is written and formatted.
- Lint passes.
- Tests pass (or the reason they could not run is documented).
- Documentation is updated.
- Changes are committed on a feature branch.
- A pull request is opened for review.

## 8. Handoffs

- Record handoffs in DEVELOPMENT_LOG.md.
- A handoff must state: what was done, what remains, blockers, and next steps.
- The next agent must read DEVELOPMENT_LOG.md before starting.
