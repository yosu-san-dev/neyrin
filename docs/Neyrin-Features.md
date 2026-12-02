# Neyrin — Feature Checklist

The complete list of features: what's done, what's partly done, and what's still to build. Use it as the checklist while writing code. Every feature has an ID (like `VC-12`), so you can reference it in commits, notes and TODOs.

Status checked against the codebase on **2026-11-28**.

**Legend**

| Mark | Meaning |
|---|---|
| ✅ | Done and tested |
| 🟡 | Partly done, or done but needs a change |
| ⬜ | To do, part of the MVP |
| ⏳ | Later, after the MVP |
| ❌ | Decided against, out of scope |

**MVP** = the backend MVP defined on 2026-11-28: scan the vault, parse frontmatter, classify every note against the schema, read-only Doctor report, one safe frontmatter fix, index generation for one folder. Everything marked ⬜ belongs to it, plus the schema work it depends on.

---

## 0. Project health

| ID | Feature | Status | Notes |
|---|---|---|---|
| PH-01 | Cargo workspace with 3 crates (`schema-engine`, `vault-core`, `neyrin-cli`) | ✅ | Dependencies point one way: cli → vault-core → schema-engine |
| PH-02 | Strict lints (`unsafe_code = forbid`, clippy `all` + `pedantic`) | ✅ | |
| PH-03 | Shared dependency versions in `[workspace.dependencies]` | ✅ | serde, serde_json |
| PH-04 | `.gitignore` covers `target/`, `.exe`, `.env`, `node_modules/`, editor files | ✅ | |
| PH-05 | **Git repository** | ⬜ | **No `.git` folder exists.** Nothing is under version control yet. Run `git init` and commit before the next change. This is the most important item in this whole list. |
| PH-06 | GitHub remote | ⬜ | Push after PH-05. Also a portfolio item. |
| PH-07 | `README.md` at the project root | 🟡 | It's currently in `docs/`. GitHub only shows a root README. |
| PH-08 | `docs/Neyrin-Workflow.md` | ⬜ | Exists in the chat, not in `docs/` yet |
| PH-09 | Empty `app/` folder | 🟡 | Rename to `apps/desktop/` per the folder layout, or delete until step 9 |
| PH-10 | `cargo fmt` + `cargo clippy` clean before every commit | ⬜ | Make it a habit from the first commit |
| PH-11 | CI (GitHub Actions running `cargo test` + `clippy`) | ⏳ | Nice for the portfolio, not needed for the MVP |
| PH-12 | `NOW.md` with the current step | ⏳ | Optional, for focus |

---

## 1. `schema-engine` — the rulebook

### 1.1 Data model (`model.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| SE-01 | `Schema`: `version`, `types`, `tags`, `folders`, `excluded_paths`, `plugin_keys` | ✅ | |
| SE-02 | `NoteType`: `color`, `description`, `required_keys`, `optional_keys`, `fields`, `tag_rule`, `folders` | ✅ | `type.folders` = folders where this type usually lives |
| SE-03 | `FieldDef`: `kind`, `allowed_values`, `allow_empty`, `required_when` | ✅ | The earlier `pattern` field was removed |
| SE-04 | `FieldKind` enum: any, string, string-list, date, year, week-code, month-code, quarter-code, scenario-ref, url | 🟡 | Works, but several variants are specific to your current vault (see SE-60) |
| SE-05 | `FieldCondition` (`required_when`: field + equals) | ✅ | |
| SE-06 | `TagRule` enum: topical, exactly-one-folder-tag, role-only, empty | 🟡 | Works, vault-specific (see SE-60) |
| SE-07 | `TagTaxonomy`: `folder_tags`, `topical_tags`, `role_tags`, `forbidden_tags` | 🟡 | Works, vault-specific (see SE-60) |
| SE-08 | `TagDef`: `category`, `description` | ✅ | |
| SE-09 | `FolderMode` enum: normal, read-only, hidden | ✅ | |
| SE-10 | `FolderRule`: `mode`, `color`, `generate_index` | ✅ | |
| SE-11 | `deny_unknown_fields` on every struct (typos rejected) | ✅ | |
| SE-12 | `BTreeMap` everywhere (stable key order on save) | ✅ | |
| SE-13 | `#[serde(default)]` on optional parts | ✅ | |
| SE-14 | Doc comments on structs and fields | 🟡 | Struct-level comments exist, field-level ones were removed. Add them back where a field's meaning isn't obvious |

### 1.2 Loading and saving (`loader.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| SE-20 | `SCHEMA_DIR_NAME` / `SCHEMA_FILE_NAME` constants | ✅ | |
| SE-21 | `schema_path(vault_root)` | ✅ | |
| SE-22 | `load_from_str` (parse + validate) | ✅ | |
| SE-23 | `load_from_path` (read file + parse + validate) | ✅ | |
| SE-24 | `load_from_vault` | ✅ | |
| SE-25 | `to_pretty_json` (validates before saving, trailing newline) | ✅ | |
| SE-26 | Atomic save of `schema.json` | ⏳ | Goes through the safe writer (VC-60) once it exists |
| SE-27 | Migration of older schema versions | ⏳ | Needed the first time you bump `version` |

### 1.3 Errors (`error.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| SE-30 | `SchemaIssue { path, message }` with `Display` | ✅ | |
| SE-31 | `SchemaError`: `Io`, `Json`, `UnsupportedVersion`, `InvalidSchema(Vec<SchemaIssue>)` | ✅ | |
| SE-32 | `Display`, `std::error::Error` with `source()`, `From<serde_json::Error>` | ✅ | Hand-written, no `thiserror` |
| SE-33 | Unambiguous issue paths | ⬜ | `folders.01 Projects.color` is ambiguous because folder names can contain dots. Use a list of path segments. The UI needs this to highlight the right field |
| SE-34 | Older vs newer version distinction | ⬜ | Older → "migrate", newer → "update Neyrin". Today both are just "unsupported" |

### 1.4 Validation of the rulebook (`validate.rs`)

Done:

| ID | Rule | Status |
|---|---|---|
| SE-40 | Version must equal `CURRENT_VERSION` | ✅ |
| SE-41 | Type name not empty | ✅ |
| SE-42 | Type color is valid hex (`#RGB` / `#RRGGBB`) | ✅ |
| SE-43 | No blank or duplicate keys in `required_keys` / `optional_keys` | ✅ |
| SE-44 | A key can't be both required and optional | ✅ |
| SE-45 | Every entry in `fields` must be listed in required or optional keys | ✅ |
| SE-46 | No blank or duplicate `allowed_values` | ✅ |
| SE-47 | `required_when`: field not empty, not itself, must be a declared key, value must be allowed for that key | ✅ |
| SE-48 | `type.folders` entries not empty | ✅ |
| SE-49 | Tags: no empty names, no whitespace, no duplicates per group | ✅ |
| SE-50 | Tag group conflicts: folder vs topical, forbidden vs folder / topical / role | ✅ |
| SE-51 | Folder rule: path not empty, color valid hex, no index in read-only or hidden folders | ✅ |
| SE-52 | `excluded_paths` and `plugin_keys` entries not empty | ✅ |
| SE-53 | All problems collected in one pass | ✅ |

To do:

| ID | Rule | Status | Notes |
|---|---|---|---|
| SE-54 | Type names are slugs (lowercase, digits, hyphens) and unique ignoring case | ⬜ | `Project` and `project` are both accepted today |
| SE-55 | Obsidian tag rules: letters, digits, `_`, `-`, `/` only; not all digits; unique ignoring case | ⬜ | Obsidian treats `#Rust` and `#rust` as the same tag |
| SE-56 | Folder paths normalized: forward slashes, no leading slash, no `..`, unique ignoring case | ⬜ | Windows ignores case, so `01 projects` = `01 Projects` |
| SE-57 | `allowed_values` only allowed on `any`, `string`, `string-list` kinds | ⬜ | `allowed_values` on a `date` field makes no sense |
| SE-58 | `type.folders` must not point into hidden or read-only folders | ⬜ | |
| SE-59 | `excluded_paths` syntax defined (exact path? glob?) and validated | ⬜ | Decide the syntax first |
| SE-60 | **Generalize vault-specific parts**: `ScenarioRef`, `WeekCode`, `MonthCode`, `QuarterCode`, `RoleOnly`, `role_tags`, `folder_tags` | ⏳ | Your planned schema redesign. These are your vault's rules written as Rust enums, so changing them means changing code, not JSON. Aim: tag groups and formats defined in the JSON |
| SE-61 | `deprecated` flag on types (valid, hidden from "new note") | ⏳ | For legacy types like the old daily logs |
| SE-62 | Vault-wide `common_keys` (`type`, `tags`, `description` for every type) | ⏳ | Avoids repeating them in every type |
| SE-63 | Per-type stats options (which metrics to show) | ⏳ | Could live in `settings.json` instead |

### 1.5 Defaults (`defaults.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| SE-70 | Default schema loaded from JSON via `include_str!` | ✅ | `defaults.rs` is now 21 lines |
| SE-71 | Move the 730-line `samples/default.json` to a **test fixture** | 🟡 | Your decision: it's the AI's guess at your full vault, not a real default. Rename it, e.g. `samples/full_schema.json`, and keep its test |
| SE-72 | Real minimal default: version, no types, no tags, `.obsidian` and `.neyrin` hidden | ⬜ | Used only when opening a vault without `.neyrin/` (APP-03) |
| SE-73 | Test "default covers all 24 legend types" | 🟡 | Becomes a fixture test after SE-71 |

### 1.6 Schema editing API (used by the Types and Tags screen)

| ID | Feature | Status | Notes |
|---|---|---|---|
| SE-80 | Add / edit / remove a type, re-validated before saving | ⏳ | |
| SE-81 | Add / edit / remove a tag | ⏳ | |
| SE-82 | Block deleting a type or tag still used by notes (returns the list of notes) | ⏳ | Needs `vault-core` to count usage |
| SE-83 | Rename a key across the schema (and preview affected notes) | ⏳ | Migration tool, like `started` → `date` |
| SE-84 | Generate a JSON Schema of `schema.json` with `schemars` | ⏳ | Editor autocomplete for hand-editing |

### 1.7 Tests

| ID | Test | Status |
|---|---|---|
| SE-90 | `tests/load.rs`: sample loads, missing optional keys OK, misspelled key rejected, round trip, loads from sample vault on disk, default from path, missing file → `Io` (7 tests) | ✅ |
| SE-91 | `tests/validate.rs`: 11 tests, one per rule group plus multi-issue | ✅ |
| SE-92 | One test per new rule SE-54 to SE-59 | ⬜ |

---

## 2. `.neyrin/` folder

| ID | Feature | Status | Notes |
|---|---|---|---|
| NY-01 | `.neyrin/schema.json` | ✅ | Format defined, loader works |
| NY-02 | `.neyrin/vault.json`: id (UUID), name, format version, created date | ⬜ | Decided on 2026-11-28 (proposal, confirm). Lets global config find the vault even if it moves |
| NY-03 | `.neyrin/settings.json`: words per page, index name pattern, default sort, stats options | ⏳ | Behavior, not rules |
| NY-04 | `.neyrin/templates/<type>.md` | ⏳ | Note body templates |
| NY-05 | Cache, undo journal and logs stored **outside** the vault, in the app data folder under the vault id | ⏳ | They describe the machine, not the notes |
| NY-06 | Missing `vault.json` with existing `.neyrin/` = broken, ask the user | ⏳ | Never guess |

---

## 3. `vault-core` — the engine

### 3.1 Frontmatter splitting (`frontmatter.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-01 | `split_frontmatter(&str) -> (Option<&str>, &str)` | ✅ | Explicit lifetime removed, good |
| VC-02 | Opening `---` must be the first line | ✅ | |
| VC-03 | Closing `---` must be a full line; `---` in the body ignored | ✅ | |
| VC-04 | `\r\n` line endings | ✅ | |
| VC-05 | Empty frontmatter | ✅ | |
| VC-06 | 7 unit tests | ✅ | |
| VC-07 | Return an **enum** instead of `Option`: `Valid`, `None`, `BlankLineBefore`, `Unclosed` | ⬜ | The Doctor needs to know *why* |
| VC-08 | Return byte offsets (where frontmatter starts/ends, where body starts) | ⬜ | The safe writer needs them to replace only the frontmatter |
| VC-09 | Extra tests: closing `---` at end of file with no newline; `----` must not close; Turkish characters; `--- ` with trailing space | ⬜ | Decide the trailing-space rule, then test it |
| VC-10 | BOM at the start of the file | ⬜ | Your vault has none today. Detect it, don't break on it |
| VC-11 | Detect line ending style per file (LF / CRLF) | ⬜ | So writes preserve it |

### 3.2 YAML parsing (`yaml.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-20 | Choose a YAML crate | ⬜ | `serde_yaml` is unmaintained. Compare current options before choosing |
| VC-21 | Parse frontmatter text into an ordered key → value map | ⬜ | Keep key order |
| VC-22 | Invalid YAML returns an error with line info, never panics | ⬜ | Sample: `Invalid Yaml.md` |
| VC-23 | Duplicate keys detected and reported | ⬜ | |
| VC-24 | Value kinds: string, number, bool, list, null, nested map | ⬜ | Inline `[a, b]` and block lists both parse to a list |
| VC-25 | Tests against every sample note | ⬜ | |

### 3.3 The note record (`note.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-30 | `Note` struct: path (vault-relative), name, modification time, size, frontmatter state, parsed keys, type, description, tags | ⬜ | The one record every part passes around |
| VC-31 | Note name = file name without `.md` | ⬜ | |
| VC-32 | Tag normalization (strip `#`, handle inline and block lists) | ⬜ | |

### 3.4 Folders and paths (`folders.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-40 | Resolve the mode for any path by the **nearest parent rule** (inheritance) | ⬜ | `.obsidian: hidden` must also hide `.obsidian/plugins/…` |
| VC-41 | Path comparison ignoring case | ⬜ | Windows |
| VC-42 | Path normalization: vault-relative, forward slashes | ⬜ | |
| VC-43 | `excluded_paths` matching | ⬜ | After SE-59 defines the syntax |
| VC-44 | Folder color lookup (manual color or neutral) | ⏳ | For the UI tree |

### 3.5 Scanning (`scanner.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-50 | Walk the vault recursively | ⬜ | |
| VC-51 | Skip hidden folders entirely | ⬜ | Sample: `.obsidian/`, `.neyrin/` |
| VC-52 | Only `.md` files are notes; other files listed or ignored | ⬜ | Sample: `image.png` |
| VC-53 | UTF-8 decode; invalid UTF-8 recorded as a problem, never crashes | ⬜ | |
| VC-54 | Run each note through split → parse → classify | ⬜ | |
| VC-55 | Plugin notes detected by `plugin_keys` and marked protected | ⬜ | Sample: `Sketch.excalidraw.md` |
| VC-56 | Read-only folders: scanned, marked protected | ⬜ | |
| VC-57 | Scan summary: total, with/without frontmatter, per folder | ⬜ | First real output. Should be near 241 / 44 on a copy of your vault |
| VC-58 | Progress reporting (callback or channel) | ⏳ | For the UI progress bar |
| VC-59 | Fast re-scan of a single file | ⏳ | For the watcher |

### 3.6 Catalog (`catalog.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-60 | In-memory collection of all `Note`s | ⬜ | A cache, always rebuildable from files |
| VC-61 | Lookup by path, by name (ignoring case), by type, by folder, by tag | ⬜ | |
| VC-62 | Usage counts per type and per tag | ⬜ | Needed for SE-82 and the Tags screen |
| VC-63 | Undefined tags (used in notes, missing from the legend) | ⬜ | Catches typos |
| VC-64 | Persisted cache in the app data folder | ⏳ | Speeds up startup |

### 3.7 Classification (`classify.rs`)

Each note gets exactly one primary state:

| ID | State | Status | Sample note |
|---|---|---|---|
| VC-70 | `Ok` | ⬜ | `Good Project.md` |
| VC-71 | `NoFrontmatter` | ⬜ | `No Frontmatter.md` |
| VC-72 | `BlankLineBefore` | ⬜ | `Blank Line Before.md` |
| VC-73 | `Unclosed` | ⬜ | `Unclosed.md` |
| VC-74 | `InvalidYaml` | ⬜ | `Invalid Yaml.md` |
| VC-75 | `UnknownType` (no `type` or type not in schema) | ⬜ | `Unknown Type.md` |
| VC-76 | `MissingKeys` | ⬜ | `Missing Keys.md` |
| VC-77 | `InvalidValues` (not in `allowed_values`, wrong `kind`, empty when `allow_empty` is false, `required_when` broken) | ⬜ | `Wrong Status.md` |
| VC-78 | `InvalidTags` (breaks the type's `tag_rule`, forbidden tag, undefined tag) | ⬜ | `Işık Notu.md` has `öğrenme`, not in any legend |
| VC-79 | `MissingDescription` | ⏳ | When `description` becomes a common key |
| VC-80 | `Protected` (hidden/read-only folder, plugin key, excluded path) | ⬜ | `Sketch.excalidraw.md` |
| VC-81 | Unknown keys (not required, not optional) reported | ⬜ | Info level, never auto-removed |
| VC-82 | "Type usually lives elsewhere" (note not in any of `type.folders`) | ⏳ | Info only. Neyrin never moves notes |
| VC-83 | `FieldKind` checks: date `YYYY-MM-DD`, year, week/month/quarter codes, scenario ref, URL | ⬜ | |
| VC-84 | Severity: error / warning / info | ⬜ | Proposal: YAML and structure errors = error, keys and values = warning, description and location = info |
| VC-85 | All issues kept, not only the primary state | ⬜ | A note can have several problems; the Doctor shows all |

### 3.8 Doctor (`doctor.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-90 | Report: every non-`Ok` note, grouped by state and folder, with counts | ⬜ | Read-only. The MVP's main output |
| VC-91 | Suggested fix for `BlankLineBefore` (remove blank lines) | ⬜ | The safest first fix |
| VC-92 | Suggested fix for `MissingKeys` (add keys with defaults or empty values) | ⬜ | |
| VC-93 | Suggested fix for `NoFrontmatter` (type guessed from folder via `type.folders`, date from file creation time) | ⏳ | |
| VC-94 | Suggested fix for `InvalidValues` (offer the allowed values) | ⏳ | Needs UI choice |
| VC-95 | `InvalidYaml` and `Unclosed`: explain, never auto-fix | ⬜ | |
| VC-96 | Fix preview as a before/after diff of the frontmatter only | ⬜ | |
| VC-97 | Dry run for bulk fixes (list every change, write nothing) | ⏳ | |
| VC-98 | Bulk apply, respecting protected notes and folders | ⏳ | |

### 3.9 Writing

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-100 | `writer.rs`: the only code that writes files | ⬜ | |
| VC-101 | Refuse writes in hidden, read-only, excluded or plugin-owned notes | ⬜ | |
| VC-102 | Re-check modification time and size before writing; refuse on change (conflict) | ⬜ | Obsidian may have edited the file |
| VC-103 | Write to a temp file in the same folder, then rename over the original (atomic) | ⬜ | |
| VC-104 | Skip writing when content is identical | ⬜ | |
| VC-105 | Create-new mode that fails if the file exists | ⏳ | For "new note" |
| VC-106 | `patch.rs`: change frontmatter keys, preserving key order, unknown keys, line endings, trailing newline, inline vs block list style | ⬜ | The hard part of writing |
| VC-107 | Insert a new frontmatter block into a note without one | ⏳ | |
| VC-108 | Body bytes never touched | ⬜ | Test it: body before == body after |
| VC-109 | `journal.rs`: record previous content for undo | ⏳ | Stored outside the vault (NY-05) |
| VC-110 | Undo last fix / undo a bulk run | ⏳ | |
| VC-111 | Remember own writes so the watcher ignores them | ⏳ | |

### 3.10 Index generation (`index_gen.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-120 | Build index text for one folder: `[[Note Name]] - description` per note | ⬜ | |
| VC-121 | Subfolders listed, linking to their own index note | ⬜ | |
| VC-122 | Index note name from pattern containing the folder name (`00 {folder} Index`) | ⬜ | Keeps names unique in the vault |
| VC-123 | Frontmatter: `type: index`, `scope` from the folder path, `generated: true` | ⬜ | |
| VC-124 | Generated notice line ("written by Neyrin") | ⬜ | |
| VC-125 | The index doesn't list itself | ⬜ | |
| VC-126 | Natural sort (`S2` before `S10`) | ⬜ | |
| VC-127 | Configurable sort order | ⏳ | From `settings.json` |
| VC-128 | Notes without description listed by name only | ⬜ | |
| VC-129 | Only for folders with `generate_index: true` | ⬜ | |
| VC-130 | Write only if changed (VC-104) | ⬜ | |
| VC-131 | Regenerate all indexes | ⏳ | |

### 3.11 Names (`names.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-140 | Check a new name against all note names, ignoring case and `.md` | ⏳ | For "new note" |
| VC-141 | Also check against `aliases` in frontmatter | ⏳ | |
| VC-142 | Report existing duplicate names in the vault | ⏳ | Your vault has zero today; keep it that way |

### 3.12 Stats (`stats.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-150 | Words, characters, pages (words ÷ words per page) | ⏳ | |
| VC-151 | Exclude frontmatter, code blocks, `%% comments %%` (each switchable) | ⏳ | |
| VC-152 | Per-type on/off and words-per-page override | ⏳ | |
| VC-153 | Folder totals | ⏳ | |
| VC-154 | Cache by modification time and size | ⏳ | |

### 3.13 Watcher (`watcher.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-160 | Watch the open vault for create / modify / delete / rename | ⏳ | Needed by the desktop app, not the CLI |
| VC-161 | Debounce bursts of events | ⏳ | |
| VC-162 | Re-scan only changed files | ⏳ | |
| VC-163 | `schema.json` change → reload schema, re-classify all notes | ⏳ | |
| VC-164 | Ignore Neyrin's own writes | ⏳ | |

### 3.14 Errors (`error.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-170 | `VaultError`: read failure, not UTF-8, write conflict, protected path, schema error | ⬜ | Create it when you need the second kind of error |

---

## 4. `neyrin-cli`

| ID | Feature | Status | Notes |
|---|---|---|---|
| CL-01 | Read one note, print frontmatter and body line counts | ✅ | |
| CL-02 | Errors to stderr with `eprintln!`, exit code 1 on failure | ⬜ | Still `println!` and `return` |
| CL-03 | Usage text says `neyrin` (the binary name), not `neyrin-cli` | ⬜ | |
| CL-04 | Remove the commented-out code blocks | ⬜ | Git remembers them once PH-05 exists |
| CL-05 | Subcommands: `neyrin check <note>` | ⬜ | Split into `commands/` when the 2nd command arrives |
| CL-06 | `neyrin scan <vault>` (VC-57 summary) | ⬜ | |
| CL-07 | `neyrin doctor <vault>` (VC-90 report) | ⬜ | |
| CL-08 | `neyrin doctor <vault> --fix <note>` (one safe fix with preview) | ⬜ | |
| CL-09 | `neyrin index <vault> <folder>` | ⬜ | |
| CL-10 | `neyrin schema check <vault>` (load + validate, print all issues) | ⬜ | Easy, uses existing code |
| CL-11 | `--dry-run` flag for every writing command | ⏳ | |
| CL-12 | Argument parsing library (e.g. `clap`) | ⏳ | When `env::args` gets messy |

---

## 5. Global config (app data folder)

| ID | Feature | Status | Notes |
|---|---|---|---|
| GC-01 | List of known vaults (id, absolute path, display name) | ⏳ | Absolute paths never go inside the vault |
| GC-02 | Last opened vault | ⏳ | |
| GC-03 | Theme, window size, UI preferences | ⏳ | |
| GC-04 | Per-vault cache and journal folders keyed by vault id | ⏳ | NY-05 |
| GC-05 | Reusable presets (e.g. a starter schema) | ⏳ | Only once a second vault exists |

---

## 6. Desktop app (Tauri + TypeScript)

### 6.1 Bridge

| ID | Feature | Status | Notes |
|---|---|---|---|
| APP-01 | Tauri project in `apps/desktop/` | ⏳ | |
| APP-02 | App state holding the open vault, schema and catalog | ⏳ | |
| APP-03 | Commands: `list_vaults`, `add_vault`, `open_vault`, `get_tree`, `get_note`, `get_issues`, `suggest_fix`, `apply_fix`, `dry_run`, `undo`, `create_note`, `check_name`, `update_frontmatter`, `get_schema`, `save_type`, `delete_type`, `save_tag`, `set_folder_rule`, `generate_index`, `get_stats` | ⏳ | Thin wrappers, no logic |
| APP-04 | Events: `scan_progress`, `scan_finished`, `note_changed`, `note_removed`, `schema_changed`, `write_conflict` | ⏳ | |
| APP-05 | `api.ts`: the only TypeScript file that calls Rust | ⏳ | |
| APP-06 | TypeScript types mirroring `Note`, `Schema`, `Issue` | ⏳ | |

### 6.2 Screens

| ID | Screen | Status | Key features |
|---|---|---|---|
| UI-01 | Vault picker | ⏳ | Add vault, recent vaults, create `.neyrin/` if missing, show schema errors |
| UI-02 | Tree | ⏳ | Folders and notes, type colors, folder colors (neutral until set), status flags, stats, choose which folders to show, open in Obsidian (`obsidian://` link) |
| UI-03 | Doctor | ⏳ | Issues grouped by state/folder, counts, fix preview (diff), apply / edit / skip, bulk with dry run, undo |
| UI-04 | New note | ⏳ | Pick type → generated form, destination suggested from `type.folders`, live name check, template, preview, create |
| UI-05 | Note properties | ⏳ | Frontmatter form from the type, live validation, save via patch, conflict → reload |
| UI-06 | Types and Tags | ⏳ | Table: types × keys; add / edit / delete type; color picker; tags grouped with descriptions and usage counts; undefined tags flagged; deletion blocked when in use |
| UI-07 | Folder settings | ⏳ | Mode, color, generate index, sort order; inheritance shown |
| UI-08 | Index generator | ⏳ | Preview per folder, regenerate one or all |
| UI-09 | Settings | ⏳ | Stats settings, words per page, theme |

### 6.3 Design

| ID | Feature | Status | Notes |
|---|---|---|---|
| DS-01 | `docs/Design.md`: tokens and principles (colors, type scale, spacing, radii, density, motion, tone) | ⏳ | Write before UI-01 |
| DS-02 | `tokens.css` generated from / matching Design.md | ⏳ | |
| DS-03 | Type colors readable in light and dark themes | ⏳ | |
| DS-04 | Component specs (tree row, color dot, flag badge, form field) | ⏳ | After the screens exist |

---

## 7. AI bridge (MCP)

| ID | Feature | Status | Notes |
|---|---|---|---|
| AI-01 | MCP server exposing read-only tools: list notes by type, get note with frontmatter, folder index, search by tag, Doctor issues | ⏳ | Read-only first |
| AI-02 | Language choice: Rust (reuses `vault-core`) or Python (career practice) | ⏳ | A small Python version could come earlier, reading files directly |
| AI-03 | Write tools (apply a fix) behind explicit approval | ⏳ | Only after you trust it |
| AI-04 | `AGENTS.md` / vault instructions generated from the schema | ⏳ | |

---

## 8. Boundary with the novel plugin

The EOTT novel system is a **separate Obsidian plugin** (decided 2026-11-28). Neyrin's only job is to stay out of its way.

| ID | Feature | Status | Notes |
|---|---|---|---|
| NV-01 | The plugin marks its notes with its own frontmatter key (e.g. `eott-entity`) | ⏳ | Decide the key name when the plugin starts |
| NV-02 | That key listed in `plugin_keys`, so Neyrin treats those notes as protected | ⏳ | Uses VC-55, already planned |

---

## 9. Sample vault and test data

| ID | Feature | Status | Notes |
|---|---|---|---|
| TD-01 | `samples/vault/` with `.neyrin/schema.json` | ✅ | |
| TD-02 | Good, missing keys, wrong status projects | ✅ | |
| TD-03 | No frontmatter, blank line before, unclosed, invalid YAML, unknown type | ✅ | |
| TD-04 | Real CRLF file (`Windows Endings.md` has `\r`) | ✅ | |
| TD-05 | Turkish characters in name and frontmatter | ✅ | |
| TD-06 | Excalidraw plugin note | ✅ | |
| TD-07 | Non-note file (`image.png`) and `.obsidian/` folder | ✅ | |
| TD-08 | Sample `schema.json` lists `excalidraw-plugin` in `plugin_keys` | ⬜ | Otherwise VC-55 has nothing to test |
| TD-09 | A read-only folder and a hidden folder in the sample schema | ⬜ | |
| TD-10 | A folder with `generate_index: true` and notes with `description` | ⬜ | For VC-120 |
| TD-11 | Nested subfolders (2–3 levels) | ⬜ | For VC-40 inheritance and VC-121 |
| TD-12 | A note with unknown keys, one with block-list tags, one with no trailing newline | ⬜ | |
| TD-13 | Two notes whose names differ only by case (in separate folders) | ⏳ | For VC-142 |
| TD-14 | `samples/vault/.neyrin/vault.json` | ⬜ | After NY-02 |
| TD-15 | A copy of your real vault for testing, outside the repo (`test-vault/` is already gitignored) | ⬜ | Never the real one |

---

## 10. Out of scope (decided)

| ID | Feature | Status | Reason |
|---|---|---|---|
| X-01 | Renaming notes and rewriting links | ❌ | Obsidian owns links |
| X-02 | Moving existing notes | ❌ | For now. Neyrin may only *suggest* a location (VC-82) |
| X-03 | A Markdown editor | ❌ | Obsidian is the editor |
| X-04 | JSON indexes | ❌ | Replaced by generated folder notes |
| X-05 | The logging system (Lyorio) | ❌ | Scrapped. Old logs stay as data |
| X-06 | Templater integration | ❌ | Not used, being disabled |
| X-07 | Novel timelines, profiles, world calendars | ❌ | In Neyrin: no. They belong to the novel plugin (section 8) |

---

## 11. Suggested order for `vault-core`

1. **PH-05**: `git init` and a first commit.
2. **VC-07, VC-08, VC-09**: finish `frontmatter.rs`.
3. **VC-20 to VC-25**: `yaml.rs`.
4. **VC-30 to VC-32**: `note.rs`.
5. **VC-40 to VC-43, VC-50 to VC-57**: folders and scanner → `neyrin scan` (CL-06).
6. **VC-60 to VC-63**: catalog.
7. **VC-70 to VC-85**: classify → `neyrin doctor` (CL-07, VC-90).
8. **VC-100 to VC-108**: writer and patch → first real fix (CL-08, VC-91).
9. **VC-120 to VC-130**: index generation (CL-09).

That's the backend MVP. Schema rules SE-54 to SE-59 can slot in whenever a step needs them.
