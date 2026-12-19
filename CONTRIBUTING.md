# CONTRIBUTING.md — Universal Sync Bridge

Thank you for contributing. Please follow these steps.

## 1. Before You Start

- Read PROJECT_BIBLE.md for vision and principles.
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

## 7. Reporting Issues

- Describe the problem, steps to reproduce, and expected vs actual behavior.
- Do not include secrets or private data.
