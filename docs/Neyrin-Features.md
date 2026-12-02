# Neyrin — Feature Checklist

The complete list of features: what's done, what's partly done, and what's still to build. Use it as the checklist while writing code. Every feature has an ID (like `VC-12`), so you can reference it in commits, notes and TODOs.

Status checked against the codebase on **2026-12-02**, after the fixes from the code review (see section 11).

**Legend**

| Mark | Meaning |
|---|---|
| ✅ | Done and tested |
| 🟡 | Partly done, or done but needs a change |
| ⬜ | To do, part of the MVP |
| ⏳ | Later, after the MVP |
| ❌ | Decided against, out of scope |

**MVP** = the backend MVP defined on 2026-11-28: scan the vault, parse frontmatter, classify every note against the schema, read-only Doctor report, one safe frontmatter fix, index generation for one folder. Everything marked ⬜ belongs to it, plus the schema work it depends on.

**Where the MVP stands:** all four commands (`neyrin scan`, `neyrin doctor`, `neyrin doctor --fix`, `neyrin index`) work and are tested on the sample vault. What's left before trusting it on a copy of the real vault: TD-15 (run it there and compare the numbers), the schema rules SE-54 to SE-59, and the sample-vault gaps TD-09 to TD-11.

---

## 0. Project health

| ID | Feature | Status | Notes |
|---|---|---|---|
| PH-01 | Cargo workspace with 3 crates (`schema-engine`, `vault-core`, `neyrin-cli`) | ✅ | Dependencies point one way: cli → vault-core → schema-engine. The CLI names `Schema` through a re-export from `vault-core`, so it still depends on `vault-core` only |
| PH-02 | Strict lints (`unsafe_code = forbid`, clippy `all` + `pedantic`) | ✅ | |
| PH-03 | Shared dependency versions in `[workspace.dependencies]` | ✅ | serde, serde_json, yaml-rust2 |
| PH-04 | `.gitignore` covers `target/`, `.exe`, `.env`, `node_modules/`, editor files, `test-vault/` | ✅ | |
| PH-05 | Git repository | ✅ | |
| PH-06 | GitHub remote | ✅ | `github.com/yosu-san-dev/neyrin` |
| PH-07 | `README.md` at the project root | ✅ | |
| PH-08 | `docs/Neyrin-Workflow.md` | ⬜ | Still not in `docs/` |
| PH-09 | Empty `app/` folder | ✅ | Removed. `apps/desktop/` gets created with APP-01 |
| PH-10 | `cargo fmt` + `cargo clippy` clean before every commit | ✅ | Clean on 2026-12-02. Keep the habit |
| PH-11 | CI (GitHub Actions running `cargo test` + `clippy`) | ⏳ | Nice for the portfolio, not needed for the MVP |
| PH-12 | `NOW.md` with the current step | ⏳ | Optional, for focus |

---

## 1. `schema-engine` — the rulebook

### 1.1 Data model (`model.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| SE-01 | `Schema`: `version`, `types`, `tags`, `folders`, `excluded_paths`, `plugin_keys` | ✅ | |
| SE-02 | `NoteType`: `color`, `description`, `required_keys`, `optional_keys`, `fields`, `tag_rule`, `folders` | ✅ | `type.folders` = folders where this type usually lives |
| SE-03 | `FieldDef`: `kind`, `allowed_values`, `allow_empty`, `required_when` | ✅ | |
| SE-04 | `FieldKind` enum: any, string, string-list, date, year, week-code, month-code, quarter-code, scenario-ref, url | 🟡 | Works, but several variants are specific to your current vault (see SE-60) |
| SE-05 | `FieldCondition` (`required_when`: field + equals) | ✅ | Meaning decided on 2026-12-02, see VC-87 |
| SE-06 | `TagRule` enum: topical, exactly-one-folder-tag, role-only, empty | 🟡 | Works, vault-specific (see SE-60) |
| SE-07 | `TagTaxonomy`: `folder_tags`, `topical_tags`, `role_tags`, `forbidden_tags` | 🟡 | Works, vault-specific (see SE-60) |
| SE-08 | `TagDef`: `category`, `description` | ✅ | |
| SE-09 | `FolderMode` enum: normal, read-only, hidden | ✅ | |
| SE-10 | `FolderRule`: `mode`, `color`, `generate_index` | ✅ | |
| SE-11 | `deny_unknown_fields` on every struct (typos rejected) | ✅ | |
| SE-12 | `BTreeMap` everywhere (stable key order on save) | ✅ | |
| SE-13 | `#[serde(default)]` on optional parts | ✅ | |
| SE-14 | Doc comments on structs and fields | 🟡 | Struct-level comments exist; fields still have none (only `// TypeName` markers). Add them where a field's meaning isn't obvious |

### 1.2 Loading and saving (`loader.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| SE-20 | `SCHEMA_DIR_NAME` / `SCHEMA_FILE_NAME` constants | ✅ | |
| SE-21 | `schema_path(vault_root)` | ✅ | |
| SE-22 | `load_from_str` (parse + validate) | ✅ | |
| SE-23 | `load_from_path` (read file + parse + validate) | ✅ | |
| SE-24 | `load_from_vault` | ✅ | |
| SE-25 | `to_pretty_json` (validates before saving, trailing newline) | ✅ | |
| SE-26 | Atomic save of `schema.json` | ⏳ | Can now go through `writer.rs` (VC-103) |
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
| SE-55 | Obsidian tag rules: letters, digits, `_`, `-`, `/` only; not all digits; unique ignoring case | ⬜ | Notes are now *checked* case-insensitively (VC-86), but the schema itself can still list `Rust` and `rust` as two tags. SE-49/SE-50 compare exactly |
| SE-56 | Folder paths normalized: forward slashes, no leading slash, no `..`, unique ignoring case | ⬜ | Windows ignores case, so `01 projects` = `01 Projects` |
| SE-57 | `allowed_values` only allowed on `any`, `string`, `string-list` kinds | ⬜ | `allowed_values` on a `date` field makes no sense |
| SE-58 | `type.folders` must not point into hidden or read-only folders | ⬜ | |
| SE-59 | `excluded_paths` syntax defined and validated | 🟡 | Syntax is defined and implemented in `folders::is_excluded`: exact file or folder prefix, or `folder/*`. The schema validator doesn't check entries against it yet |
| SE-60 | **Generalize vault-specific parts**: `ScenarioRef`, `WeekCode`, `MonthCode`, `QuarterCode`, `RoleOnly`, `role_tags`, `folder_tags` | ⏳ | Your planned schema redesign. These are your vault's rules written as Rust enums, so changing them means changing code, not JSON. Aim: tag groups and formats defined in the JSON |
| SE-61 | `deprecated` flag on types (valid, hidden from "new note") | ⏳ | For legacy types like the old daily logs |
| SE-62 | Vault-wide `common_keys` (`type`, `tags`, `description` for every type) | ⏳ | Avoids repeating them in every type |
| SE-63 | Per-type stats options (which metrics to show) | ⏳ | Could live in `settings.json` instead |

### 1.5 Defaults (`defaults.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| SE-70 | Default schema built in code | ✅ | `default_schema()` builds the minimal schema from SE-72 directly. No JSON file is bundled anymore |
| SE-71 | Move the 730-line schema to a **test fixture** | ✅ | Renamed to `samples/full_schema.json`. Only tests load it; nothing in the shipped code reads it |
| SE-72 | Real minimal default: version, no types, no tags, `.obsidian` and `.neyrin` hidden | ✅ | Used by `scan` when a vault has no `.neyrin/schema.json`. `doctor` refuses to run without a schema instead (CL-13) |
| SE-73 | Fixture test "full schema covers all 24 legend types" | ✅ | `tests/validate.rs` |
| SE-74 | `generated` listed in the `index` type's `optional_keys` | ✅ | In both `samples/vault/.neyrin/schema.json` and the fixture, so generated indexes don't get an "unknown key" note. **Add it to your real vault's schema too** |

### 1.6 Schema editing API (used by the Types and Tags screen)

| ID | Feature | Status | Notes |
|---|---|---|---|
| SE-80 | Add / edit / remove a type, re-validated before saving | ⏳ | |
| SE-81 | Add / edit / remove a tag | ⏳ | |
| SE-82 | Block deleting a type or tag still used by notes (returns the list of notes) | ⏳ | Usage counts exist (VC-62) |
| SE-83 | Rename a key across the schema (and preview affected notes) | ⏳ | Migration tool, like `started` → `date` |
| SE-84 | Generate a JSON Schema of `schema.json` with `schemars` | ⏳ | Editor autocomplete for hand-editing |

### 1.7 Tests

| ID | Test | Status |
|---|---|---|
| SE-90 | `tests/load.rs`: 8 tests (sample loads, `generated` key, misspelled key rejected, round trip, sample vault on disk, minimal default, fixture from path, missing file → `Io`) | ✅ |
| SE-91 | `tests/validate.rs`: 13 tests, one per rule group plus multi-issue, default and fixture validity | ✅ |
| SE-92 | One test per new rule SE-54 to SE-59 | ⬜ |

---

## 2. `.neyrin/` folder

| ID | Feature | Status | Notes |
|---|---|---|---|
| NY-01 | `.neyrin/schema.json` | ✅ | Format defined, loader works |
| NY-02 | `.neyrin/vault.json`: id (UUID), name, format version, created date | ⬜ | Decided on 2026-11-28 (proposal, confirm). Lets global config find the vault even if it moves |
| NY-03 | `.neyrin/settings.json`: words per page, index name pattern, default sort, stats options | ⏳ | Behavior, not rules. The index name pattern would replace the built-in rule from VC-122 |
| NY-04 | `.neyrin/templates/<type>.md` | ⏳ | Note body templates |
| NY-05 | Cache, undo journal and logs stored **outside** the vault, in the app data folder under the vault id | ⏳ | They describe the machine, not the notes |
| NY-06 | Missing `vault.json` with existing `.neyrin/` = broken, ask the user | ⏳ | Never guess |

---

## 3. `vault-core` — the engine

### 3.1 Frontmatter splitting (`frontmatter.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-01 | `split_frontmatter(&str) -> Split` | ✅ | |
| VC-02 | Opening `---` must be the first line | ✅ | |
| VC-03 | Closing `---` must be a full line; `---` in the body ignored | ✅ | |
| VC-04 | `\r\n` line endings | ✅ | |
| VC-05 | Empty frontmatter | ✅ | |
| VC-06 | Unit tests | ✅ | 11 tests in `tests/frontmatter.rs` |
| VC-07 | Return an **enum**: `Valid`, `Missing`, `BlankLineBefore`, `Unclosed` | ✅ | |
| VC-08 | Return byte offsets (`fm_start`, `fm_end`, body start) | ✅ | Used by `patch.rs` |
| VC-09 | Extra tests: closing `---` at EOF with no newline; `----` must not close; Turkish characters; `--- ` with trailing space | ✅ | Decided: a trailing space makes it *not* a delimiter |
| VC-10 | BOM at the start of the file | ✅ | Detected and preserved |
| VC-11 | Detect line ending style per file (LF / CRLF) | ✅ | Writes preserve it |

### 3.2 YAML parsing (`yaml.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-20 | Choose a YAML crate | ✅ | `yaml-rust2` |
| VC-21 | Parse frontmatter text into an ordered key → value map | ✅ | `Frontmatter { entries: Vec<(String, Value)> }` keeps order |
| VC-22 | Invalid YAML returns an error with line info, never panics | ✅ | Sample: `Invalid Yaml.md` |
| VC-23 | Duplicate keys detected and reported | ✅ | Sample: `Duplicate Keys.md` |
| VC-24 | Value kinds: string, number, bool, list, null, nested map | ✅ | Inline `[a, b]` and block lists both parse to a list |
| VC-25 | Tests against every sample note | ✅ | |

### 3.3 The note record (`note.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-30 | `Note` struct: path, name, mtime, size, line ending, BOM, split kind, parsed keys, YAML error, type, description, tags, protected | ✅ | |
| VC-31 | Note name = file name without `.md` | ✅ | |
| VC-32 | Tag normalization (strip `#`, handle inline and block lists) | ✅ | Original spelling kept on the note; comparisons go through `tag_key` / `same_tag` (VC-86) |

### 3.4 Folders and paths (`folders.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-40 | Resolve the mode for any path by the **nearest parent rule** (inheritance) | ✅ | |
| VC-41 | Path comparison ignoring case | ✅ | |
| VC-42 | Path normalization: vault-relative, forward slashes | ✅ | |
| VC-43 | `excluded_paths` matching | ✅ | Exact path, folder prefix, or `folder/*` (see SE-59) |
| VC-44 | Folder color lookup (manual color or neutral) | ⏳ | For the UI tree |
| VC-45 | **Every dot-folder is hidden**, whatever the schema says | ✅ | Added 2026-12-02. `mode_for` returns `Hidden` for any path with a segment starting with `.` (`.trash`, `.git`, `01 Projects/.cache`), so scanner, writer and index generator all skip them. A schema rule can't make one visible |

### 3.5 Scanning (`scanner.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-50 | Walk the vault recursively | ✅ | Hand-written recursion with `read_dir` |
| VC-51 | Skip hidden folders entirely | ✅ | Hidden folders from the schema **and** every dot-file or dot-folder (VC-45), without descending |
| VC-52 | Only `.md` files are notes; other files counted | ✅ | `other_files`. Symlinks are never followed; since 2026-12-02 they are listed in `skipped_symlinks` and printed by `neyrin scan` |
| VC-53 | UTF-8 decode; invalid UTF-8 recorded as a problem, never crashes | ✅ | Goes to `failures` |
| VC-54 | Run each note through split → parse | ✅ | Classification happens later, in `classify.rs` |
| VC-55 | Plugin notes detected by `plugin_keys` and marked protected | ✅ | Sample: `Sketch.excalidraw.md` |
| VC-56 | Read-only folders: scanned, marked protected | ✅ | |
| VC-57 | Scan summary: total, with/without frontmatter, per folder, per type, per tag | ✅ | `neyrin scan`. Not yet compared with your real vault (should be near 241 / 44), see TD-15 |
| VC-58 | Progress reporting (callback or channel) | ⏳ | For the UI progress bar |
| VC-59 | Fast re-scan of a single file | ⏳ | For the watcher |

The symlink test (in `tests/scanner.rs`) skips itself on Windows machines that can't create symlinks (they need Developer Mode or admin rights), so it has only run where symlinks are allowed.

### 3.6 Catalog (`catalog.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-60 | In-memory collection of all `Note`s | ✅ | Stores indexes into `Vec<Note>`, not references |
| VC-61 | Lookup by path, by name (ignoring case), by type, by folder, by tag | ✅ | Tag lookup ignores case since 2026-12-02 |
| VC-62 | Usage counts per type and per tag | ✅ | Tag counts merge `Rust` / `rust`; keys are lowercase |
| VC-63 | Undefined tags (used in notes, missing from the legend) | ✅ | Case-insensitive; protected notes skipped |
| VC-64 | Persisted cache in the app data folder | ⏳ | Speeds up startup |

### 3.7 Classification (`classify.rs`)

Each note gets exactly one primary state:

| ID | State | Status | Sample note |
|---|---|---|---|
| VC-70 | `Ok` | ✅ | `Good Project.md` |
| VC-71 | `NoFrontmatter` | ✅ | `No Frontmatter.md` |
| VC-72 | `BlankLineBefore` | ✅ | `Blank Line Before.md` |
| VC-73 | `Unclosed` | ✅ | `Unclosed.md` |
| VC-74 | `InvalidYaml` | ✅ | `Invalid Yaml.md`, `Duplicate Keys.md` |
| VC-75 | `UnknownType` (no `type` or type not in schema) | ✅ | `Unknown Type.md` |
| VC-76 | `MissingKeys` | ✅ | `Missing Keys.md` |
| VC-77 | `InvalidValues` (not in `allowed_values`, wrong `kind`, empty when `allow_empty` is false, `required_when` warning) | ✅ | `Wrong Status.md` |
| VC-78 | `TagIssues` (breaks the type's `tag_rule`, forbidden tag, undefined tag) | ✅ | `Described Note.md` against the full fixture |
| VC-79 | `MissingDescription` | ⏳ | When `description` becomes a common key |
| VC-80 | `Protected` (read-only folder, plugin key, excluded path) | ✅ | `Sketch.excalidraw.md` |
| VC-81 | Unknown keys (not required, not optional) reported | ✅ | Info level (`InfoOnly` state), never auto-removed |
| VC-82 | "Type usually lives elsewhere" (note not in any of `type.folders`) | ⏳ | Info only. Neyrin never moves notes |
| VC-83 | `FieldKind` checks: date, year, week/month/quarter codes, scenario ref, URL | ✅ | Since 2026-12-02 dates must be real calendar days: `2026-02-31` is rejected, leap years handled |
| VC-84 | Severity: error / warning / info | ✅ | |
| VC-85 | All issues kept, not only the primary state | ✅ | Field, tag and key issues are all kept. Structural problems (no frontmatter, unclosed, bad YAML, unknown type) stop the check, because nothing after them can be read |
| VC-86 | **Tag comparisons ignore case**, like Obsidian | ✅ | Added 2026-12-02. `#Rust` matches the legend's `rust` for topical, folder, role and forbidden tags |
| VC-87 | **`required_when` checks both directions** | ✅ | Decided 2026-12-02. Condition holds and key missing → `MissingKey` (error, the Doctor offers to add it empty). Key present but condition doesn't hold → `RequiredWhen` (warning). Example: `status: done` requires `completed`; `completed` on an active project is a warning |

### 3.8 Doctor (`doctor.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-90 | Report: every non-`Ok` note, grouped by state and folder, with counts | ✅ | Read-only. Errors first |
| VC-91 | Suggested fix for `BlankLineBefore` (remove blank lines) | ✅ | |
| VC-92 | Suggested fix for `MissingKeys` | ✅ | Since 2026-12-02 the value is left **empty** (`status:`) for you to fill in. It is never guessed from `allowed_values`. List keys get `[]`. The empty key then shows as an `EmptyValue` warning until filled |
| VC-93 | Suggested fix for `NoFrontmatter` (type guessed from folder via `type.folders`, date from file creation time) | ⏳ | |
| VC-94 | Suggested fix for `InvalidValues` (offer the allowed values) | ⏳ | Needs UI choice |
| VC-95 | `InvalidYaml` and `Unclosed`: explain, never auto-fix | ✅ | |
| VC-96 | Fix preview of the frontmatter only, before and after | ✅ | Shown by `neyrin doctor --fix` before asking to apply. Before/after blocks, not a line diff |
| VC-97 | Dry run for bulk fixes (list every change, write nothing) | ⏳ | |
| VC-98 | Bulk apply, respecting protected notes and folders | ⏳ | |

### 3.9 Writing

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-100 | `writer.rs`: the only code that writes files | ✅ | `write_note` (existing notes) and `write_generated_file` (generated files) |
| VC-101 | Refuse writes in hidden, read-only, excluded or plugin-owned notes | ✅ | Dot-folders included (VC-45) |
| VC-102 | Re-check modification time and size before writing; refuse on change (conflict) | ✅ | `write_note` only |
| VC-103 | Write to a temp file in the same folder, then rename over the original (atomic) | ✅ | |
| VC-104 | Skip writing when content is identical | ✅ | mtime left untouched |
| VC-105 | Create-new mode that fails if the file exists | ⏳ | For "new note" |
| VC-106 | `patch.rs`: change frontmatter keys, preserving key order, unknown keys, line endings, BOM, trailing newline | ✅ | Line-based: only the touched line changes, so list style is preserved |
| VC-107 | Insert a new frontmatter block into a note without one | ⏳ | |
| VC-108 | Body bytes never touched | ✅ | Tested byte-for-byte, including CRLF |
| VC-109 | `journal.rs`: record previous content for undo | ⏳ | Stored outside the vault (NY-05) |
| VC-110 | Undo last fix / undo a bulk run | ⏳ | |
| VC-111 | Remember own writes so the watcher ignores them | ⏳ | |
| VC-112 | **Generated files never overwrite hand-written ones** | ✅ | Added 2026-12-02. `write_generated_file` replaces an existing file only if its frontmatter has `generated: true` (a real boolean; `"true"` in quotes doesn't count). Otherwise it fails with `VaultError::NotGenerated` and the file is untouched |
| VC-113 | Quote values in `add_key` / `set_value` | ⏳ | Values go in as raw YAML. Safe for what the Doctor inserts today (empty or `[]`), but a value containing `: ` or `#`, or starting with `[`, would change the YAML. Needed before VC-94 or UI-05 write user-typed values |

### 3.10 Index generation (`index_gen.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-120 | Build index text for one folder: `[[Note Name]] - description` per note | ✅ | |
| VC-121 | Subfolders listed | ✅ | Changed 2026-12-02, see VC-133 |
| VC-122 | Index note name `00 {folder} Index`, folder number dropped | ✅ | Changed 2026-12-02: `01 Projects` → `00 Projects Index`, matching your vault. Only a leading number followed by a separator is dropped (`S2 Early` and `3D Models` stay as they are). The vault root gets `00 Vault Index` |
| VC-123 | Frontmatter: `type: index`, `scope` from the folder path, `generated: true`, folder tag | ✅ | |
| VC-124 | Generated notice line ("Written by Neyrin") | ✅ | |
| VC-125 | The index doesn't list itself | ✅ | |
| VC-126 | Natural sort (`S2` before `S10`) | ✅ | |
| VC-127 | Configurable sort order | ⏳ | From `settings.json` |
| VC-128 | Notes without description listed by name only | ✅ | |
| VC-129 | Only for folders with `generate_index: true` | ✅ | Inherited by subfolders through the nearest-parent rule, like folder modes. A subfolder rule with `generate_index: false` switches it off |
| VC-130 | Write only if changed | ✅ | |
| VC-131 | Regenerate all indexes | ⏳ | |
| VC-132 | **Unique index names when folder names repeat** | ✅ | Decided 2026-12-02. If another folder in the vault has the same name, parent folder names are added until the name is unique: `01 Projects/Templates` → `00 Projects Templates Index`, `11 Vaults Systems/Templates` → `00 Vaults Systems Templates Index`. A name that is already unique stays short. Downside: adding a second folder with the same name later renames the first one's index |
| VC-133 | **Subfolder links only where an index exists** | ✅ | Added 2026-12-02. A subfolder with an index enabled is linked (`- [[00 X Index]]`). Any other is listed as plain text (`- X/`), so the index never links to a note that won't exist. Hidden and dot-folders are left out |
| VC-134 | **Refuse when another note already has the index name** | ✅ | Added 2026-12-02. Fails with `VaultError::NameConflict` and names the other note's path |
| VC-135 | Configurable index name pattern | ⏳ | NY-03 |

### 3.11 Names (`names.rs`)

| ID | Feature | Status | Notes |
|---|---|---|---|
| VC-140 | Check a new name against all note names, ignoring case and `.md` | ⏳ | For "new note". `Catalog::by_name` already does the lookup |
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
| VC-170 | `VaultError`: `Io`, `InvalidUtf8`, `PathOutsideVault`, `Schema`, `WriteConflict`, `ProtectedPath`, `NotGenerated`, `NameConflict` | ✅ | The last two were added 2026-12-02 |

---

## 4. `neyrin-cli`

| ID | Feature | Status | Notes |
|---|---|---|---|
| CL-01 | Read one note, print frontmatter and body line counts | ✅ | `neyrin check <note>` |
| CL-02 | Errors to stderr with `eprintln!`, exit code 1 on failure | ✅ | |
| CL-03 | Usage text says `neyrin` (the binary name) | ✅ | |
| CL-04 | Remove the commented-out code blocks | ✅ | |
| CL-05 | Subcommands in `commands/` | ✅ | `check`, `scan`, `doctor`, `index` |
| CL-06 | `neyrin scan <vault>` (VC-57 summary) | ✅ | Also prints read failures and skipped symlinks |
| CL-07 | `neyrin doctor <vault>` (VC-90 report) | ✅ | |
| CL-08 | `neyrin doctor <vault> --fix <note>` (one safe fix with preview) | ✅ | Asks `[y/N]` before writing |
| CL-09 | `neyrin index <vault> <folder>` | ✅ | |
| CL-10 | `neyrin schema check <vault>` (load + validate, print all issues) | ⬜ | Easy, uses existing code |
| CL-11 | `--dry-run` flag for every writing command | ⏳ | |
| CL-12 | Argument parsing library (e.g. `clap`) | ⏳ | When `env::args` gets messy |
| CL-13 | `doctor` refuses to run without `.neyrin/schema.json` | ✅ | Added 2026-12-02. It never judges notes by rules you didn't write. `scan` still works without a schema |

---

## 5. Global config (app data folder)

| ID | Feature | Status | Notes |
|---|---|---|---|
| GC-01 | List of known vaults (id, absolute path, display name) | ⏳ | Absolute paths never go inside the vault |
| GC-02 | Last opened vault | ⏳ | |
| GC-03 | Theme, window size, UI preferences | ⏳ | |
| GC-04 | Per-vault cache and journal folders keyed by vault id | ⏳ | NY-05 |
| GC-05 | Reusable presets (e.g. a starter schema) | ⏳ | Only once a second vault exists. `samples/full_schema.json` could become one |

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
| NV-02 | That key listed in `plugin_keys`, so Neyrin treats those notes as protected | ⏳ | The mechanism (VC-55) is done; only the key is missing |

---

## 9. Sample vault and test data

| ID | Feature | Status | Notes |
|---|---|---|---|
| TD-01 | `samples/vault/` with `.neyrin/schema.json` | ✅ | |
| TD-02 | Good, missing keys, wrong status projects | ✅ | |
| TD-03 | No frontmatter, blank line before, unclosed, invalid YAML, duplicate keys, unknown type | ✅ | |
| TD-04 | Real CRLF file (`Windows Endings.md` has `\r`) | ✅ | |
| TD-05 | Turkish characters in name and frontmatter | ✅ | |
| TD-06 | Excalidraw plugin note | ✅ | |
| TD-07 | Non-note file (`image.png`) and `.obsidian/` folder | 🟡 | `.obsidian/` is empty, so git doesn't track it and a fresh clone won't have it. Put a small file in it (e.g. `app.json`) |
| TD-08 | Sample `schema.json` lists `excalidraw-plugin` in `plugin_keys` | ✅ | |
| TD-09 | A read-only folder and a hidden folder in the sample schema | 🟡 | Hidden: `.obsidian`, `.neyrin`. No read-only folder yet; tests add one in code |
| TD-10 | A folder with `generate_index: true` and notes with `description` | 🟡 | `01 Projects` has the index enabled, but none of its notes has a `description`. `Described Note.md` is in `02 Notes` |
| TD-11 | Nested subfolders (2–3 levels) | ⬜ | Tests build nested temp vaults instead. Adding them here would let you see VC-132/VC-133 output by running the CLI |
| TD-12 | A note with unknown keys, one with block-list tags, one with no trailing newline | ✅ | `Block List Tags.md`, `Closing At Eof.md` |
| TD-13 | Two notes whose names differ only by case (in separate folders) | ⏳ | For VC-142 |
| TD-14 | `samples/vault/.neyrin/vault.json` | ⬜ | After NY-02 |
| TD-15 | Run all commands on a copy of your real vault, outside the repo | ⬜ | `test-vault/` exists and is gitignored. Steps: add `generated` to the `index` type (SE-74), run `scan` and compare with 241 / 44, read the `doctor` report, then try `index` on one folder |
| TD-16 | `samples/full_schema.json` fixture (your full vault schema) | ✅ | Formerly `samples/default.json` (SE-71) |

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

## 11. Code review follow-ups (2026-12-02)

Where each review point ended up.

**Must fix before running `index` on a copy of the vault: all done.**

| Review point | Feature | Status |
|---|---|---|
| Index names keep the folder number (`00 01 Projects Index`) | VC-122 | ✅ |
| `write_vault_file` can overwrite a hand-written note | VC-112 | ✅ |
| Duplicate index names (`Templates`, `Plans` in two places) | VC-132, VC-134 | ✅ |
| Subfolder links to indexes that won't exist | VC-133 | ✅ |

**Should fix soon: all done.**

| Review point | Feature | Status |
|---|---|---|
| Only dot-folders listed in the schema are skipped | VC-45, VC-51 | ✅ |
| Fallback schema is the 730-line guess | SE-71, SE-72, CL-13 | ✅ |
| `generated` isn't a known key of the `index` type | SE-74 | ✅ (sample schemas; add it to the real one) |
| `required_when` only checks one direction | VC-87 | ✅ |
| Suggested fix fills in the first allowed value | VC-92 | ✅ |
| Tag comparisons are case-sensitive | VC-86 (notes), SE-55 (schema) | ✅ / ⬜ |

**Small things**

| Review point | Feature | Status |
|---|---|---|
| `is_valid_date` accepts `2026-02-31` | VC-83 | ✅ |
| `add_key` inserts values as-is | VC-113 | ⏳ Documented on the function; needed before user-typed values |
| Symlinks skipped without being counted | VC-52 | ✅ |

---

## 12. Next steps

1. **TD-15**: run `scan`, `doctor` and `index` on the copy of the real vault. First add `generated` to its `index` type (SE-74). It is the first real test of everything above.
2. **CL-10**: `neyrin schema check`. Small, and useful while editing the real schema.
3. **SE-54 to SE-59** with their tests (SE-92), especially SE-55 (tags unique ignoring case) to match VC-86.
4. **TD-07, TD-09 to TD-11**: fill the sample vault gaps.
5. **SE-33, SE-34**: before the desktop app needs precise error locations.
6. **PH-08**: write `docs/Neyrin-Workflow.md`.

After that, the backend MVP is complete and the Tauri app (section 6) can start on top of it.
