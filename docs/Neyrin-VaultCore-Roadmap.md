# vault-core — Build Roadmap

The order to build `vault-core` in, one stage at a time. Each stage ends with something you can run or test, and each one only uses what the stages before it built.

Feature IDs refer to `Neyrin-Features.md`.

---

## Rules for every stage

1. **Write the tests first** (or at least alongside), using the notes in `samples/vault/`. A stage is done when its tests pass, not when the code "looks right".
2. **`cargo fmt` and `cargo clippy` clean** before you call a stage done.
3. **Commit at the end of every stage.** One stage = at least one commit, with the feature IDs in the message (`VC-07 VC-08: frontmatter split returns enum with offsets`).
4. **Never point the code at your real vault.** Use `samples/vault/`, and later a copy in `test-vault/` (already gitignored).
5. **Keep `lib.rs` as the front door only:** `pub mod` lines and a few `pub use` re-exports.

---

## Map

```
Stage 0  Groundwork              git, sample vault additions
Stage 1  frontmatter.rs v2       enum result + byte offsets
Stage 2  yaml.rs                 frontmatter text → ordered values
Stage 3  note.rs + error.rs      one file on disk → one Note
Stage 4  folders.rs              path → folder mode (inheritance)
Stage 5  scanner.rs              whole vault → Vec<Note>        ★ neyrin scan
Stage 6  catalog.rs              lookups and usage counts
Stage 7  classify.rs             Note + Schema → issues
Stage 8  doctor.rs               the report                      ★ neyrin doctor
Stage 9  writer.rs               safe, atomic writes
Stage 10 patch.rs                change frontmatter, keep format ★ first real fix
Stage 11 index_gen.rs            folder index notes              ★ neyrin index
         ─────────────── backend MVP done ───────────────
Later    names, stats, journal, watcher
```
 
★ = a CLI command you can show someone.

---

## Stage 0 — Groundwork

**Goal:** a safe place to work and test data that covers what's coming.

**Tasks**
1. `git init`, first commit of everything as it is now. (PH-05)
2. In `samples/vault/.neyrin/schema.json` add:
   - `"plugin_keys": ["excalidraw-plugin"]` (TD-08)
   - a `folders` section with one `read-only` folder and one `hidden` folder (TD-09)
   - one folder with `"generate_index": true` (TD-10)
3. Add to the sample vault:
   - a nested folder 2–3 levels deep with a note at each level (TD-11)
   - a note with an unknown key, one with block-list tags, one with no trailing newline (TD-12)
   - a few notes with a `description:` key (for Stage 11)
4. Clean up the CLI: errors via `eprintln!`, `std::process::exit(1)` on failure, usage text says `neyrin`, remove commented-out code. (CL-02 to CL-04)

**Done when:** `cargo test` passes, everything is committed.

---

## Stage 1 — `frontmatter.rs` v2

**Goal:** the splitter tells you *why* there's no frontmatter, and *where* everything is in the file.

**New Rust ideas**
- **Enums that carry data**, like `Valid { … }` holding fields while `Missing` holds nothing.
- **A struct that holds `&str` needs a lifetime.** This is the case I wrongly told you about before: a single function returning slices doesn't need `<'a>`, but a *struct or enum storing* a `&str` does:
  ```rust
  pub enum Split<'a> {
      Valid { frontmatter: &'a str, body: &'a str, /* offsets */ },
      Missing,
      BlankLineBefore,
      Unclosed,
  }
  ```
- `usize` byte offsets and slicing by them.

**Tasks**
1. Change the return type to the enum. (VC-07)
2. Add byte offsets: where the frontmatter text starts, where it ends, where the body starts. The writer will use them to replace only the frontmatter. (VC-08)
3. `BlankLineBefore`: the file starts with blank lines, then a valid block. Detect it, don't just return `Missing`.
4. Detect the line ending style (`\n` or `\r\n`) and return it too. (VC-11)
5. Detect and skip a BOM (`\u{FEFF}`) at the start. (VC-10)

**Tests** (VC-09): your 7 existing ones, updated, plus:
- closing `---` as the very last line with no newline after it
- `----` (four dashes) does not close
- Turkish characters inside the frontmatter
- `--- ` with a trailing space (decide: accepted or not, then test your decision)
- blank line before → `BlankLineBefore`
- the sample notes `Blank Line Before.md`, `Unclosed.md`, `No Frontmatter.md`, `Windows Endings.md`, loaded with `include_str!`

**Done when:** every sample note splits into the variant you'd expect.

---

## Stage 2 — `yaml.rs`

**Goal:** turn frontmatter text into keys and values, in their original order, without crashing on bad YAML.

**Choosing a crate (VC-20).** `serde_yaml` is no longer maintained. Before choosing, check the current state of the options. When I last looked, `yaml-rust2` and `saphyr` were the actively maintained ones, and both keep key order. Pick one, but don't let its types leak through your code (see below).

**New Rust ideas**
- **Wrapping an outside library in your own types.** Define your own enum and convert the library's value into it:
  ```rust
  pub enum Value { Null, Bool(bool), Number(String), String(String), List(Vec<Value>), Map(Vec<(String, Value)>) }
  pub struct Frontmatter { pub entries: Vec<(String, Value)> }
  ```
  Then the rest of `vault-core` never knows which YAML crate you used, and switching later touches only this file.
- `Vec<(String, Value)>` keeps order without another crate. Lookup by key is a linear search, which is fine for 5–15 keys.
- **Recursion**, for lists and maps inside lists.

**Tasks**
1. `parse(text: &str) -> Result<Frontmatter, YamlError>`. (VC-21)
2. Invalid YAML returns an error with a line number if the crate gives one. Never `unwrap`. (VC-22)
3. Duplicate top-level keys detected. (VC-23) Many YAML parsers silently keep the last one, so you may need a simple separate check: scan lines that start with `key:` at column 0 and look for repeats.
4. Helper methods: `get(key)`, `get_str(key)`, `get_list(key)`, `keys()`.
5. Inline `[a, b]` and block lists both become `Value::List`. (VC-24)

**Tests** (VC-25): every sample note with a valid block parses; `Invalid Yaml.md` returns an error; `Işık Notu.md` keeps its Turkish values exactly; a duplicate key is reported.

**Done when:** you can print the parsed keys of every sample note.

---

## Stage 3 — `note.rs` and `error.rs`

**Goal:** one function that reads one file and produces one `Note`.

**New Rust ideas**
- `std::fs::metadata`, `SystemTime`, `PathBuf` vs `&Path`.
- **Your own error enum with `From` impls**, so `?` converts errors for you. You already wrote this pattern in `schema-engine/src/error.rs`, so this is a repeat with new variants.
- `String::from_utf8` failing returns an error instead of panicking.

**Tasks**
1. `error.rs`: `VaultError` with variants for read failure (with path), invalid UTF-8 (with path), and later write conflict and protected path. (VC-170)
2. `note.rs`: the `Note` struct (VC-30):
   - `rel_path` (vault-relative, forward slashes), `name` (file name without `.md`, VC-31)
   - `modified`, `size`
   - `split_kind` (which Stage 1 variant)
   - `frontmatter: Option<Frontmatter>`, `yaml_error: Option<String>`
   - convenience fields filled from the frontmatter: `note_type`, `tags`, `description`
3. `tags` normalization: strip a leading `#`, accept inline and block lists, keep the original spelling. (VC-32)
4. `read_note(vault_root: &Path, path: &Path) -> Result<Note, VaultError>`.

**Ownership note:** `Note` should own its data (`String`, `Vec`), not hold `&str` slices into the file text. The file text is dropped after reading, so slices into it can't live in the `Note`. That means converting with `.to_string()` / `.to_owned()` at this boundary, which is normal.

**Done when:** a test reads each sample note into a `Note` and checks its fields.

---

## Stage 4 — `folders.rs`

**Goal:** for any path, answer "what mode is this in, and is it excluded?"

**New Rust ideas**
- `Path::strip_prefix`, `components()`, iterating parent folders.
- Pure functions with no I/O: the easiest kind to test.

**Tasks**
1. Normalize a path: vault-relative, forward slashes, no leading slash. (VC-42)
2. `mode_for(path, &schema) -> FolderMode` using the **nearest parent rule**: check `a/b/c`, then `a/b`, then `a`, and take the first rule found; default `Normal`. (VC-40)
3. Compare ignoring case (`to_lowercase()` on both sides). (VC-41)
4. `is_excluded(path, &schema)`. Decide the `excluded_paths` syntax first (SE-59). A simple choice is "exact folder prefix", with glob patterns later. (VC-43)

**Tests:** `.obsidian/plugins/x/data.json` is hidden because `.obsidian` is; a subfolder of a read-only folder is read-only; a subfolder with its own rule overrides its parent; `01 projects` matches the rule for `01 Projects`.

**Done when:** all inheritance cases pass.

---

## Stage 5 — `scanner.rs` ★ `neyrin scan`

**Goal:** the whole vault in, a list of notes out. Your first real output.

**New Rust ideas**
- Walking directories. Either write the recursion yourself with `std::fs::read_dir` (good practice), or use the `walkdir` crate, whose `filter_entry` lets you skip hidden folders without entering them.
- Collecting results and problems separately: a file that fails to read shouldn't stop the whole scan.

**Tasks**
1. Walk the vault. Skip hidden folders without descending into them. (VC-50, VC-51)
2. Only `.md` files become `Note`s. Count other files separately. (VC-52)
3. Read each note with `read_note`. Collect failures (invalid UTF-8 etc.) in a separate list. (VC-53)
4. Mark notes as protected when in a read-only folder, excluded, or carrying a `plugin_keys` key. (VC-55, VC-56)
5. `ScanResult { notes, failures, other_files }`.
6. CLI: `neyrin scan <vault>` prints totals, with and without frontmatter, by split kind, per top-level folder. (VC-57, CL-06)

**Tests:** scanning `samples/vault/` finds exactly the notes you put there; `.obsidian/` contents never appear; `Sketch.excalidraw.md` is protected; `image.png` is counted as an other file.

**Milestone:** copy your real vault into `test-vault/` and run `neyrin scan` on it. The numbers should be close to the earlier scan (285 notes, 241 with frontmatter, 44 without, 6 blank-line-before), adjusted for whatever you've changed since.

---

## Stage 6 — `catalog.rs`

**Goal:** fast questions about the scanned vault.

**New Rust ideas**
- `HashMap` for lookups.
- **Store indexes, not references.** The catalog owns `Vec<Note>`. Lookup maps store positions (`usize`) into that vector, like `HashMap<String, usize>` for name → note. Storing `&Note` inside the same struct that owns the notes is a self-referencing struct, which Rust doesn't allow. This is the most common ownership wall people hit at this point.

**Tasks**
1. `Catalog::from_scan(scan) -> Catalog`. (VC-60)
2. Lookups: by path, by name (lowercased), by type, by folder, by tag. (VC-61)
3. Usage counts per type and per tag. (VC-62)
4. Tags used in notes but missing from the schema's legend. (VC-63)

**Tests:** lookups on the sample vault; usage counts match what you count by hand.

**Done when:** `neyrin scan` can also print type and tag usage counts.

---

## Stage 7 — `classify.rs`

**Goal:** compare each note against the schema and list everything wrong.

**New Rust ideas**
- `match` on several enums together.
- Functions that borrow both (`&Note`, `&Schema`) and return owned results.
- Small validators per `FieldKind`, written as plain functions (date format, year, URL, codes).

**Tasks**
1. `Issue { code, severity, key: Option<String>, message }` and `IssueCode` enum: `NoFrontmatter`, `BlankLineBefore`, `Unclosed`, `InvalidYaml`, `UnknownType`, `MissingKey`, `InvalidValue`, `WrongKind`, `EmptyValue`, `RequiredWhen`, `InvalidTag`, `ForbiddenTag`, `UndefinedTag`, `UnknownKey`. (VC-70 to VC-81)
2. `Severity`: error, warning, info. (VC-84)
3. Order of checks:
   1. protected → stop, state `Protected` (VC-80)
   2. split kind not valid → structural issue, stop
   3. YAML error → `InvalidYaml`, stop
   4. no `type` or unknown type → `UnknownType`, stop
   5. required keys present, values allowed, kinds correct, `allow_empty`, `required_when` (VC-76, VC-77, VC-83)
   6. tags against the type's `tag_rule` and the taxonomy (VC-78)
   7. keys that are neither required nor optional → `UnknownKey` at info level (VC-81)
4. Return **all** issues, plus a primary state for the tree view. (VC-85)

**Tests:** one test per sample note, checking the exact issue codes it gets. This is where your sample vault pays off.

**Done when:** every sample note gets exactly the issues you'd expect.

---

## Stage 8 — `doctor.rs` ★ `neyrin doctor`

**Goal:** the read-only report. The core of the MVP.

**Tasks**
1. `DoctorReport`: notes with issues, grouped by issue code and by folder, with counts. (VC-90)
2. Suggested fixes as data, not applied yet: `Fix::RemoveBlankLinesBefore`, `Fix::AddKey { key, value }`. (VC-91, VC-92)
3. `InvalidYaml` and `Unclosed` get an explanation and no automatic fix. (VC-95)
4. CLI: `neyrin doctor <vault>` prints the report, errors first. (CL-07)

**Milestone:** run it on `test-vault/`. This is the first time the app tells you something real and useful about your vault.

---

## Stage 9 — `writer.rs`

**Goal:** the only code allowed to change a file, and it can't lose data.

**New Rust ideas**
- `std::fs::write` to a temp file, then `std::fs::rename` over the original. On Windows, `rename` replaces an existing file, but test it on your machine.
- The `tempfile` crate as a **dev-dependency**, to make throwaway folders in tests.

**Tasks**
1. Refuse writes to protected notes or non-normal folders. (VC-101)
2. Before writing, re-read the file's modification time and size. If they differ from the `Note`, refuse with a conflict error. (VC-102)
3. Write to `name.md.neyrin-tmp` in the same folder, then rename over the original. (VC-103)
4. If the new content equals the old, do nothing. (VC-104)

**Tests (in a temp folder, never the sample vault itself):** a write succeeds; a write to a read-only folder is refused; changing the file between reading and writing produces a conflict; identical content leaves the modification time unchanged.

**Done when:** you trust it. This is the stage to be paranoid about.

---

## Stage 10 — `patch.rs` ★ first real fix

**Goal:** change frontmatter while keeping everything else byte-for-byte.

**Approach: edit lines, don't re-serialize YAML.** Turning the parsed YAML back into text would reorder keys, change quoting and rewrite list styles. Instead, use the Stage 1 offsets and edit the frontmatter **as lines**:
- **add a key:** insert `key: value` as a new line just before the closing `---`
- **set a top-level value:** replace the text after `key:` on that one line
- **remove blank lines before:** delete the leading blank lines of the file

Leave nested values and multi-line lists for later. The MVP doesn't need them.

**Tasks**
1. `remove_blank_lines_before(text) -> String`. The safest first fix, and no YAML involved. (VC-91)
2. `add_key(text, key, value) -> String`, using the file's own line ending. (VC-92, VC-106)
3. `set_value(text, key, value) -> String` for top-level scalar keys.
4. Every patch keeps the body untouched. Test it: body before == body after. (VC-108)
5. CLI: `neyrin doctor <vault> --fix <note>` shows the before/after frontmatter and asks for confirmation, then writes through `writer.rs`. (CL-08, VC-96)

**Tests:** patch `Blank Line Before.md`, `Missing Keys.md` and `Windows Endings.md` (CRLF must stay CRLF), then re-split and re-classify. The issue should be gone and nothing else should have changed.

**Milestone:** fix one real note in `test-vault/` from the command line, then open it in Obsidian and check it looks right.

---

## Stage 11 — `index_gen.rs` ★ `neyrin index`

**Goal:** generate one folder's index note.

**New Rust ideas**
- Building a `String` with `push_str` / `writeln!` (from `std::fmt::Write`).
- Natural sort: write your own comparison (split names into text and number chunks) or use a small crate. Writing it yourself is a good, contained exercise.

**Tasks**
1. Collect the folder's direct notes and subfolders from the catalog; skip the index note itself. (VC-120, VC-121, VC-125)
2. Name it from the pattern `00 {folder} Index`. (VC-122)
3. Frontmatter: `type: index`, `scope: <folder path>`, `generated: true`. (VC-123)
4. A one-line "written by Neyrin" notice, then `- [[Note Name]] - description`, one line per note; notes without a description list the name only. (VC-124, VC-128)
5. Subfolders as `- [[00 Subfolder Index]]`.
6. Natural sort. (VC-126)
7. Only for `generate_index: true` folders; write through `writer.rs`, skipping when unchanged. (VC-129, VC-130)
8. CLI: `neyrin index <vault> <folder>`. (CL-09)

**Tests:** generated text for the sample folder matches an expected string exactly; running it twice writes once.

**Done when:** the index note opens correctly in Obsidian, with working links.

---

## Backend MVP done

At that point you have: `neyrin scan`, `neyrin doctor`, `neyrin doctor --fix`, and `neyrin index`, all working against a copy of your real vault. That's demonstrable, and it's the foundation the Tauri app sits on.

## After the MVP (in rough order)

1. `names.rs`: name collision check (needed for "new note"). VC-140 to VC-142
2. `stats.rs`: words, characters, pages. VC-150 to VC-154
3. More fixes: new frontmatter for `NoFrontmatter`, choosing allowed values. VC-93, VC-94
4. `journal.rs`: undo. VC-109, VC-110
5. `watcher.rs`: live updates, needed once the desktop app exists. VC-160 to VC-164
6. Then the Tauri bridge and the first screen.

---

## Crates you'll likely add

| Crate | Stage | Kind | Note |
|---|---|---|---|
| a YAML parser (`yaml-rust2`, `saphyr` or whatever is current) | 2 | dependency | Check maintenance status first |
| `walkdir` | 5 | dependency | Optional; `std::fs::read_dir` + recursion works too |
| `tempfile` | 9 | **dev**-dependency | Only for tests |

Everything else is the standard library.
