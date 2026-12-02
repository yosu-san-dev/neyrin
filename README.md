# Neyrin

Local desktop app and CLI tool that sits on top of an Obsidian vault to manage frontmatter, validate vault rules, and generate indexes.

See [Neyrin-Design-Notes.md](Neyrin-Design-Notes.md) for the full design spec.

## Project Layout

```text
Neyrin/
├── Cargo.toml                 # Rust workspace root
├── .env.example               # Example local dev environment variables
├── .gitignore                 # Files excluded from Git
├── .editorconfig              # Editor formatting defaults
├── rustfmt.toml               # Rust formatter configuration
├── Neyrin-Design-Notes.md     # Design specification
└── crates/
    ├── vault-core/            # Standalone Rust library (all core vault logic)
    │   ├── Cargo.toml
    │   └── src/lib.rs
    └── neyrin-cli/            # CLI binary that calls vault-core
        ├── Cargo.toml
        └── src/main.rs
```

When the UI phase starts, the Tauri desktop shell and TypeScript frontend will sit alongside `crates/` and depend on `vault-core` the same way `neyrin-cli` does.

## Common Commands

Once Rust is installed (via [rustup](https://rustup.rs/)):

```powershell
# Run the CLI
cargo run -p neyrin-cli

# Run all tests across the workspace
cargo test

# Format code
cargo fmt

# Run the linter (Clippy)
cargo clippy --workspace --all-targets
```
