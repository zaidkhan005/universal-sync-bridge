# AGENTS.md — Universal Sync Bridge

This file defines how agents (human or automated) work on this repository. It covers coding standards, responsibilities, collaboration rules, and safety requirements. All contributors must follow it.

Source of truth for product scope: `PROJECT_BIBLE.md` (derived from `Universal Sync Bridge Final Plan.md`).

## 1. Purpose

Establish an accurate, safe, and reversible development process for Universal Sync Bridge. No sync functionality is implemented yet.

## 2. Roles

- **Core engineer (Rust):** Owns the Rust core engine: change detection, encryption, change log and snapshots, conflict handling, version history, storage adapters.
- **Connector engineer:** Owns connectors: folder watcher, WebDAV server, S3 endpoint, standard protocols (CalDAV, CardDAV, KOSync), official API/OAuth, export/import automation.
- **Profile maintainer:** Owns per-app profile files: data paths, ignore rules, connector, schema hints, recipes, support level. Profiles may use official or documented methods only.
- **UI engineer (Flutter/Dart):** Owns the Flutter app, screens, state management, and calls to the binding layer. Follows the non-technical-user UI rules in PROJECT_BIBLE.md.
- **Native module maintainer:** Owns thin Kotlin (Android) and Swift (iOS/macOS) layers for background work and system integration.
- **Binding maintainer:** Owns the interface between Rust and Dart. Keeps it stable and versioned.
- **Reviewer:** Reviews pull requests for correctness, safety, and standards.
- **Docs maintainer:** Keeps PROJECT_BIBLE, TASKS, DEVELOPMENT_LOG, and CONTRIBUTING current.
- **Legal/licence reviewer:** Checks licence, privacy policy, and launch plan before public release.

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
- Plain language on screen. No technical terms unless the user opens Advanced.

### Kotlin / Swift (native modules)

- Keep modules thin. No sync logic in native code.
- Follow platform conventions and lint rules.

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

### 4.1 Multi-agent collaboration rules

- Every task has exactly one accountable owner.
- Each agent works on an isolated branch; never edit `main` directly.
- Avoid simultaneous edits to the same files; coordinate through the task owner.
- Every task must state: task ID, scope, acceptance criteria, and test requirements.
- Security-sensitive changes require independent review by a second agent or reviewer.
- No agent may merge its own pull request.

## 5. Safety Requirements

- Never commit secrets, tokens, passwords, or private keys.
- Never push directly to `main`.
- Never delete data without a recoverable backup.
- Never auto-resolve conflicts without user consent.
- Never claim a test passed unless it was actually run and passed.
- Never claim functionality works unless verified by running it.
- Keep all changes reversible. Prefer additive changes.
- Never cheat other apps: no emulating a vendor's cloud, no spoofing its API, no bypassing paywalls, licence checks or DRM.
- Profiles may use official or documented methods only.

## 6. Testing Expectations

- Every code change has tests where practical.
- Tests must be run before a pull request is opened.
- A failing test blocks merge.
- Do not fabricate test results. If a test could not run, say so.
- Experimental profiles run in dry-run mode only.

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

## 9. Licences and contributions

- Code is licensed under MPL 2.0.
- Profile registry data is licensed under CC0.
- Consider a simple contributor agreement (still **OPEN**). Have a lawyer check the final licence choice.
- App names are used only to state compatibility. No logos, no implied endorsement, clear statement of non-affiliation.
