# Neyrin — Folder Layout

The final shape of the code project, and what every code file you write is for.

**Rule against burnout:** don't create all of these files now. Create each file only when its step comes up (the "Step" column). An empty file you won't touch for weeks is just noise. The layout tells you *where* a thing goes when you get to it, so you never have to decide that again.

Legend: ✅ exists already · 🔜 next · ⏳ later

---

## 1. The whole tree

```
Neyrin/
├── Cargo.toml                  workspace root
├── README.md
├── .gitignore                  add: *.exe, /target
├── rustfmt.toml
├── .editorconfig
│
├── docs/                       everything you read, nothing that runs
│   ├── Neyrin-Design-Notes.md  (move it here from the root)
│   ├── Neyrin-Workflow.md
│   ├── Neyrin-Folder-Layout.md (this file)
│   └── Design.md               ⏳ your design tokens and principles
│
├── samples/
│   └── vault/                  🔜 a small fake vault for testing (see section 6)
│
├── crates/
│   ├── schema-engine/          the rulebook — knows nothing about files or notes
│   ├── vault-core/             the engine — reads, checks and writes the vault
│   └── neyrin-cli/             the command-line tool you run while developing
│
└── apps/
    └── desktop/                ⏳ the Tauri app (Rust bridge + TypeScript screens)
```

Who depends on whom (one direction only, never back):

```
schema-engine  ◀──  vault-core  ◀──  neyrin-cli
                         ▲
                         └──────────  apps/desktop
```

`schema-engine` stands alone. `vault-core` uses the schema to check notes. The CLI and the desktop app both use `vault-core`. That's why there are only three crates: one per thing that truly stands on its own. Everything else (Doctor, writer, index generator) is a module **inside** `vault-core`, so you aren't writing a new `Cargo.toml` for every feature.

---

## 2. `crates/schema-engine/` — the rulebook

```
schema-engine/
├── samples/
│   └── schema.json         ✅ hand-written test schema
├── src/
│   ├── lib.rs              ✅
│   ├── model.rs            ✅
│   ├── loader.rs           ✅
│   ├── error.rs            🔜
│   ├── validate.rs         🔜
│   └── defaults.rs         ⏳
└── tests/
    ├── load.rs             ✅
    └── validate.rs         🔜
```

| File | Its job | Step |
|---|---|---|
| `lib.rs` | The crate's front door. Only `pub mod …;` lines and maybe a few `pub use` re-exports, so others can write `schema_engine::Schema`. No logic. | ✅ |
| `model.rs` | The structs that mirror `schema.json`: `Schema`, `NoteType`, `FieldDef`, later `TagDef` and `FolderRule`. Data shapes only, no logic. | ✅ |
| `loader.rs` | Text ↔ struct. `load_from_str`, `load_from_path` (reads `.neyrin/schema.json`), `to_pretty_json` (for saving). Calls `validate` after loading. | ✅ |
| `error.rs` | One `SchemaError` enum listing everything that can go wrong: can't read the file, bad JSON, unsupported version, rulebook invalid. | 🔜 |
| `validate.rs` | Checks the rulebook itself, not notes: colors are real hex, no empty names, no duplicate keys, a key isn't both required and optional, version is supported. Collects **all** problems in a list. | 🔜 |
| `defaults.rs` | Builds the starting schema Neyrin offers when a vault has no `.neyrin/` yet. | ⏳ |
| `tests/load.rs` | Loading works, missing optional parts are fine, typos are rejected. | ✅ |
| `tests/validate.rs` | Each validation rule has a test that breaks it on purpose. | 🔜 |

Later additions to `model.rs` (no new files needed): tags, folder rules, exclusions, foreign keys.

---

## 3. `crates/vault-core/` — the engine

```
vault-core/
├── src/
│   ├── lib.rs              ✅
│   ├── error.rs            ⏳
│   ├── note.rs             ⏳
│   ├── frontmatter.rs      ✅
│   ├── yaml.rs             🔜
│   ├── scanner.rs          ⏳
│   ├── folders.rs          ⏳
│   ├── classify.rs         ⏳
│   ├── catalog.rs          ⏳
│   ├── doctor.rs           ⏳
│   ├── names.rs            ⏳
│   ├── writer.rs           ⏳
│   ├── patch.rs            ⏳
│   ├── journal.rs          ⏳
│   ├── index_gen.rs        ⏳
│   ├── stats.rs            ⏳
│   └── watcher.rs          ⏳
└── tests/
    └── (one file per area, using samples/vault)
```

Grouped by what they do:

### Reading a note
| File | Its job | Step |
|---|---|---|
| `frontmatter.rs` | Splits a note's text into frontmatter and body. Later returns an enum saying *why* there's no frontmatter (none, blank line before, unclosed). | ✅ (2) |
| `yaml.rs` | Turns the frontmatter text into keys and values. Reports invalid YAML instead of crashing. | 🔜 (3) |
| `note.rs` | The `Note` struct: path, modification time, size, state, parsed keys, type, description. The one record every other part passes around. | (3–4) |

### Reading the vault
| File | Its job | Step |
|---|---|---|
| `scanner.rs` | Walks the vault folder, finds `.md` files, and runs each one through `frontmatter` → `yaml` → `classify`. Produces a list of `Note`s. | (4) |
| `folders.rs` | Answers "what mode is this path in?" by finding the nearest folder rule (normal, read-only, hidden). Rules inherit down to subfolders. | (4) |
| `catalog.rs` | The in-memory collection of all `Note`s for the open vault: look up by path, by name, by type, by folder. The cache that can always be rebuilt from the files. | (4) |

### Checking
| File | Its job | Step |
|---|---|---|
| `classify.rs` | Compares one `Note` against the schema and gives it exactly one state (`Ok`, `NoFrontmatter`, `MissingKeys`, `InvalidValues`, `Protected`, …). | (5–6) |
| `doctor.rs` | Collects every note that isn't `Ok`, groups them, and builds a **suggested fix** for each. Suggests; never writes. | (5, then 7) |
| `names.rs` | "Is this name already used?" Case-insensitive, also checks `aliases`. Used when creating a note. | ⏳ |

### Writing
| File | Its job | Step |
|---|---|---|
| `writer.rs` | The **only** code allowed to write a file. Checks folder mode, re-checks the file didn't change, writes to a temp file, renames it over the original. | (7) |
| `patch.rs` | Builds the new frontmatter text from a change ("set `status` to `done`") while keeping key order, line endings and unknown keys. Hands the result to `writer`. | (7) |
| `journal.rs` | Remembers what each write replaced, so it can be undone. | (7) |

### Generating and measuring
| File | Its job | Step |
|---|---|---|
| `index_gen.rs` | Builds the text of a folder index note (`[[Note]] - description` lines), compares with the existing file, writes only if different. | (8) |
| `stats.rs` | Counts words, characters and pages in a body, skipping code blocks and `%% comments %%`. | ⏳ |
| `watcher.rs` | Watches the vault for changes and tells the catalog which files to re-read. Ignores Neyrin's own writes. Needed by the desktop app, not the CLI. | ⏳ |

### Shared
| File | Its job | Step |
|---|---|---|
| `lib.rs` | Front door: `pub mod …;` lines only. | ✅ |
| `error.rs` | `VaultError` enum: can't read a file, not UTF-8, write conflict, protected path, and so on. Create it the first time you need a second kind of error. | ⏳ |

A note on `yaml.rs`: `serde_yaml`, the most common YAML crate, is no longer maintained. Look at the current options when you reach step 3; we can compare them then.

---

## 4. `crates/neyrin-cli/` — your test drive

```
neyrin-cli/
└── src/
    ├── main.rs             ✅
    └── commands/           ⏳
        ├── mod.rs
        ├── check.rs
        ├── scan.rs
        ├── doctor.rs
        └── index.rs
```

| File | Its job | Step |
|---|---|---|
| `main.rs` | Reads the command-line arguments and calls the right command. Prints errors with `eprintln!` and exits with code 1 on failure. No vault logic lives here. | ✅ |
| `commands/mod.rs` | Lists the command modules. | when the 2nd command appears |
| `commands/check.rs` | `neyrin check <note>` — split and parse one note, print what it found. (What `main.rs` does today.) | (2–3) |
| `commands/scan.rs` | `neyrin scan <vault>` — count notes with and without frontmatter, per folder. | (4) |
| `commands/doctor.rs` | `neyrin doctor <vault>` — print every problem and its suggested fix. Later `--apply` and `--dry-run`. | (5, 7) |
| `commands/index.rs` | `neyrin index <vault> <folder>` — generate one folder index. | (8) |

Keep `main.rs` as one file until it has two commands. Split into `commands/` then, not before.

---

## 5. `apps/desktop/` — the Tauri app (step 9, later)

You'll create this with Tauri's project generator when you get there, so the exact files may differ slightly. The shape will be:

```
apps/desktop/
├── src-tauri/                  the Rust side of the app
│   ├── src/
│   │   ├── main.rs             starts the app
│   │   ├── lib.rs              registers commands and shared state
│   │   ├── state.rs            holds the open vault and its catalog in memory
│   │   ├── commands.rs         one function per screen action (get_tree, apply_fix, …), each a thin call into vault-core
│   │   ├── events.rs           pushes scan progress and file changes to the screens
│   │   └── app_config.rs       global config: vault list, last open vault, window settings
│   └── tauri.conf.json         app name, window size, permissions
│
└── ui/                         the TypeScript side
    ├── index.html
    └── src/
        ├── main.ts             starts the UI
        ├── api.ts              the only file that talks to Rust (wraps every command)
        ├── types.ts            TypeScript versions of Note, Schema, Issue
        ├── styles/
        │   └── tokens.css      colors, spacing, type from Design.md
        ├── components/         reusable pieces: tree row, color dot, flag badge, form field
        └── screens/
            ├── VaultPicker.ts
            ├── Tree.ts
            ├── Doctor.ts
            ├── NewNote.ts
            ├── NoteProperties.ts
            ├── TypesAndTags.ts
            ├── FolderSettings.ts
            └── Settings.ts
```

Two rules for this part:
- `commands.rs` contains **no logic**. If you're writing an `if` about notes there, it belongs in `vault-core`.
- `api.ts` is the **only** TypeScript file that calls Rust. Screens call `api.ts`.

You'll pick a UI framework (or none) at step 9. The layout above works with any of them.

---

## 6. `samples/vault/` — the fake vault

A small vault you can break on purpose. Never your real notes.

```
samples/vault/
├── .neyrin/
│   └── schema.json               a copy of the test schema
├── .obsidian/                    empty, to test that hidden folders are skipped
├── 01 Projects/
│   ├── Good Project.md           valid project
│   ├── Wrong Status.md           status: archived (not allowed)
│   └── Missing Keys.md           project with no status
├── 02 Notes/
│   ├── No Frontmatter.md
│   ├── Blank Line Before.md
│   ├── Unclosed.md
│   ├── Invalid Yaml.md
│   ├── Unknown Type.md
│   ├── Windows Endings.md        \r\n line endings
│   └── Işık Notu.md              Turkish characters in name and frontmatter
├── 03 Drawings/
│   └── Sketch.excalidraw.md      has excalidraw-plugin key → must be protected
└── image.png                     non-note file, must be ignored
```

Add a file here each time you meet a new edge case. It becomes the shared input for the scanner, classifier and Doctor tests.

---

## 7. What to do right now

1. Move `Neyrin-Design-Notes.md` into `docs/`, delete `main.exe` and add `*.exe` to `.gitignore`, move `subject.md` into `samples/`.
2. Finish `schema-engine`: `error.rs`, then `validate.rs` with its tests.
3. Then back to `vault-core`: the `frontmatter.rs` enum upgrade, then `yaml.rs`.

Everything else waits for its step.
