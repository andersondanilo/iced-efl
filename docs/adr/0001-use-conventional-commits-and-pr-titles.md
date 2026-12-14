# 1. Use Conventional Commits for commit messages and pull request titles

Date: 2026-12-14

## Status

Accepted

## Context

We need a consistent, machine-readable history for this project. A uniform format makes the log easier to scan, lets us generate changelogs and derive semantic version bumps automatically, and makes it clear why a change was made.

If we squash-merge pull requests, the PR title becomes the commit message on the main branch. The PR title is therefore the part of the history that matters most, and it should follow the same rules as a commit message.

## Decision

We will follow the [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/) specification for all commit messages and for all pull request titles:

```
<type>[optional scope][!]: <description>

[optional body]

[optional footer(s)]
```

- Allowed types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.
- The description is written in the imperative mood, starts in lower case and has no trailing period.
- Breaking changes are marked with `!` after the type or scope, or with a `BREAKING CHANGE:` footer.
- Pull requests are squash-merged, and the PR title is used as the commit message. The PR title must itself be a valid Conventional Commit.
- Commits within a PR branch should also follow the format, but only the PR title is strictly enforced.

Examples:

```
feat(widget): add button widget
fix(renderer)!: change surface creation API
docs: add ADR for conventional commits
```

## Consequences

- The history is uniform and easy to read, and changelogs and version bumps can be automated.
- Contributors must learn the format. A commit-msg hook or a CI check on PR titles can help enforce it.
- Choosing a type and scope takes a little extra effort on each change.
- Squash-merging means the individual commit messages inside a PR are not kept on the main branch.
