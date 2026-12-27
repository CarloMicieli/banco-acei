# Rusty Rails 🚂

[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
![GitHub last commit](https://img.shields.io/github/last-commit/CarloMicieli/rusty-rails)
[![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)](https://v2.tauri.app/)

Rusty Rails is a desktop application that recreates an ACEI railway interlocking control panel, featuring illuminated track diagrams and interactive controls.

> 🚧 **Early development:** the features below are planned and not yet available.

It offers two operating modes:

- **Simulation Mode** – Experiment with a virtual ACEI panel and simulate railway operations.
- **DCC Mode** – Connect to and control a real model railway layout through a DCC interface.

Built with Rust and Tauri 2, Rusty Rails combines railway signalling concepts with a modern, lightweight desktop experience.

*From virtual interlocking to real railway operations.*

## Documentation

- [Documentation index](docs/README.md)
- [ACEI control panel instructions](docs/INSTRUZIONI_ACEI.md) (in Italian)
- [SVG symbols](symbols/README.md) (in Italian)

## License

Released under the [Apache License 2.0](LICENSE).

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
