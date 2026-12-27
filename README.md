# rusty-rails
Rusty Rails is a desktop application that recreates an ACEI railway interlocking control panel, featuring illuminated track diagrams and interactive controls.

## Committing

This repository follows [Conventional Commits](https://www.conventionalcommits.org/). Commit messages are composed using [Commitizen](https://commitizen-tools.github.io/commitizen/), configured through the repository's `.cz.toml` file.

Install Commitizen using [uv](https://docs.astral.sh/uv/) if you haven't already:

```bash
uv tool install commitizen
```

To create a commit, run:

```bash
cz commit
```

This launches an interactive prompt that guides you through composing a commit message using the project's configured types (e.g. `feat`, `fix`, `docs`, `chore`).

Commit messages must have the form `<type>(<scope>)!: <subject>`, where the scope and `!` are optional. For example:

```
feat(ui): add model details panel
fix: correct date parsing in exporter
```

A `commit-msg` hook in `.githooks/` rejects messages that do not match this format. Enable it once per clone:

```bash
git config core.hooksPath .githooks
```
