# CONTRIBUTING.md — Universal Sync Bridge

Thank you for contributing. Please follow these steps.

Source of truth for product scope: `PROJECT_BIBLE.md` (derived from `Universal Sync Bridge Final Plan.md`).

## 1. Before You Start

- Read PROJECT_BIBLE.md for vision, architecture, principles, and constraints.
- Read AGENTS.md for coding standards and safety rules.
- Read TASKS.md and pick a `todo` task. Update its status to `in progress`.

## 2. Branching

- Create a feature branch from `main`. Name it clearly, e.g. `feat/rust-workspace-skeleton`.
- Never commit directly to `main`.

## 3. Making Changes

- Keep changes small and reversible.
- Follow the coding standards in AGENTS.md.
- Format and lint your code.
- Add or update tests where practical.
- Preserve the full scope of the plan. Do not silently remove difficult features or simplify the architecture.

## 4. Committing

- One logical change per commit.
- Use imperative mood. Explain why, not just what.
- Never commit secrets, tokens, or credentials.

## 5. Pull Requests

- Open a pull request against `main`.
- Describe what changed and why.
- Link the task ID from TASKS.md.
- Ensure CI passes.
- Get review before merge.

## 6. Safety Rules

- No deletion without a recoverable backup.
- Every sync supports preview and rollback.
- Never push directly to `main`.
- Never claim unverified functionality.
- Never cheat other apps: no emulating a vendor's cloud, no spoofing its API, no bypassing paywalls, licence checks or DRM.
- Profiles may use official or documented methods only.
- App names are used only to state compatibility. No logos, no implied endorsement, clear statement of non-affiliation.

## 7. Licences

- Code is licensed under MPL 2.0.
- Profile registry data is licensed under CC0.
- Consider a simple contributor agreement (still open). Have a lawyer check the final licence choice.

## 8. Reporting Issues

- Describe the problem, steps to reproduce, and expected vs actual behavior.
- Do not include secrets or private data.
