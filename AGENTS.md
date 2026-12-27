# 🧬 Project

- **Name**: Rusty Rails
- **What it is**: A desktop application that recreates an ACEI railway interlocking control panel, with illuminated track diagrams and interactive controls.
- **Stack**: Not decided yet. Update this section when the toolchain is chosen.

# 🛑 Hard Constraints

- **Dependencies**: Never add or update packages without explicit user confirmation.
- **Testing Integrity**: Never skip, disable, or delete a failing test. Fix the logic, not the check.

# 📝 Commit Convention

- Follow the commit conventions configured in the root `.cz.toml`.
- Use its configured types and message format; do not hardcode conventions.
- Compose commits with `cz commit`. The `commit-msg` hook in `.githooks/` must be enabled (`git config core.hooksPath .githooks`).
- Only commit when the user asks for it.
