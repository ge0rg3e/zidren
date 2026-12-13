# Zidren commit conventions

Keep a local Git history of completed work. Make a separate commit for each
coherent change. Check the staged diff and keep unrelated edits out of it.

Use [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/).
Write a short imperative summary in English. Use lowercase types and an optional
scope, for example `feat(compiler): support array expressions`.

| Type | When to use it |
| --- | --- |
| `feat` | Add functionality for a framework user |
| `fix` | Correct a bug affecting a framework user |
| `docs` | Change documentation only |
| `style` | Adjust formatting without changing behavior |
| `refactor` | Restructure production code while preserving behavior |
| `test` | Add or revise tests without changing production code |
| `chore` | Maintain repository tooling, dependencies or build scripts |

Separate the optional body and footer sections with blank lines. Mark a
breaking change with `!` before the colon or a `BREAKING CHANGE: ...` footer.
Explain how callers should migrate.

The local hook checks the subject and the blank line before additional text.
Review the diff to choose the right type. To enable the hook in a new clone,
run `git config --local core.hooksPath .githooks` from the repository root.
