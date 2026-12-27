# Contributing

Thanks for your interest in contributing to Rusty Rails! The following guidelines will help you get started and keep collaboration smooth.

## Code of Conduct

Please be respectful and constructive in all project spaces: issues, pull requests, and reviews.

## How to File Issues

- Search existing issues before opening a new one.
- Use clear titles and give a reproducible description: steps, expected vs actual behavior, and environment details.
- For feature requests, explain the use case and possible approaches.

## Development Setup

Setup instructions will be added once the toolchain is in place. Check the README for the current state of the project.

## Branching & Pull Requests

- Create a topic branch from `main` named `feat/brief-description` or `fix/brief-description`.
- Keep changes focused and small: one logical change per pull request.
- Include tests or screenshots where applicable.
- Start the pull request title with a Conventional Commit-style summary, e.g. `feat(ui): add track diagram zoom`.
- Describe what changed and why in the pull request body.

## Commit Messages

This project follows [Conventional Commits](https://www.conventionalcommits.org/). Compose commits with `cz commit` (Commitizen) and see the [Committing](README.md#committing) section of the README for setup. The `commit-msg` hook in `.githooks/` rejects non-conforming messages once enabled with `git config core.hooksPath .githooks`.

Format:

```
<type>(<scope>)!: <subject>

<body>

<footer>
```

Common types are `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, and `chore`. The authoritative list lives in `.cz.toml`.

Examples:

- `feat(ui): add model details panel`
- `fix: correct date parsing in exporter`
- `docs: update contributing guide`

## Reviewing & Merging

- Reviews should be respectful and focused on the code.
- Maintainers may squash, rebase, or request changes before merging.

## AI Agents

Contributors using AI coding agents should read [AGENTS.md](AGENTS.md) first.

## Thank You

We appreciate your contributions!
