# Neyrin — Design Notes

Compiled 2026-11-24 from the design discussion. This is a working spec: what is decided, what is still open, and what to build in what order.

**Neyrin** is a local desktop app that sits on top of the Obsidian vault. Obsidian stays the editor. Neyrin reads the vault's `.md` files, manages frontmatter, flags problems, generates indexes, and enforces the vault's rules in code instead of in prompts.

---

## 1. Why Neyrin exists

- Too much manual work in the vault (frontmatter, indexes, sorting).
- Rules currently live in prose (Tag Legend, Vault Instructions) that AI agents must read and follow. Code should enforce them instead.
- Note names are not reliable for telling notes apart. Frontmatter `type` is the identity.
- The logging system (Lyorio) failed and is being scrapped.
- Later: a dedicated novel notes system for Echoes of the Torn (EOTT). Not part of this build.

---

## 2. Decisions made

| Area | Decision |
|---|---|
| Editor | Obsidian stays the editor. No new editor is built. |
| App type | Desktop app, runs locally, reads files directly. |
| Framework | Tauri (Rust backend, TypeScript UI). Rust and TypeScript are new. Background: Java, JavaScript (so TypeScript is a small step) and decent C. Motivation is high. |
| Build order | `vault-core` in Rust as a command-line tool first, UI second. |
| Rename / link rewriting | Out of scope. Neyrin does not rename notes or rewrite links. |
| Moving notes | Neyrin does not move existing notes for now. Routing rules only choose the folder when a new note is created. |
| Scope for now | Neyrin first fills the gaps the vault has (frontmatter, types, tags, indexes). The personal OS side (capture, tasks, dashboards) comes later, once the vault is in good shape. |
| Plugins | Hands off. Plugin-owned folders and files are not touched. |
| Templater | Not used, being disabled. Neyrin owns templates. |
| Name collisions | On note creation, scan existing names and flag a clash. |
| Sync | Not a special problem: the watcher picks up changes on disk. |
| Testing | Always on a copy of the vault, never first on the real one. |
| Config location | Hybrid: per-vault rules in `.neyrin/` inside the vault, global app settings in the app's own data folder. (Still being finalized.) |
| Multiple vaults | Supported. Each vault is its own workspace with a vault switcher. |
| Indexes | Generated automatically as folder notes (see section 9). Not JSON. |
| Index ordering | Configurable. |
| Types and tags | Managed through Neyrin screens, not edited by hand in code. |
| Design | A `Design.md` file will define tokens and principles for this UI and future designs. |

---

## 3. What the vault looks like today (scan of 2026-11-24)

- 285 `.md` notes. 241 have frontmatter, 44 do not.
- 25 distinct `type` values. Only `type` and `tags` are meant to be universal.
- 54 notes have no incoming links (orphans).
- 99 distinct broken link targets, but many are template placeholders such as `Project-or-Area` and `<YYYY-MM>`. The real broken ones include `Ashara`, `Kerwena`, `Zagris`, `Gym`, `Car`.
- Zero duplicate note names. This is why name-based links work. It must be protected.
- 37 loose files at the vault root (pasted images, PDFs, diagrams). Cause was Obsidian's `attachmentFolderPath` being `/`. It has since been changed to `09 Attachments`. The files already at the root still need moving.
- Templater syntax appears in only one file (`03 Resources/Guides/Plugins Guide.md`), probably documentation.
- All 16 folder-style wikilinks are template placeholders. 43 Markdown-style links `[text](file.md)` exist and have not been checked; they could break if a note moves.
- Plugins installed: novel-word-count, longform, obsidian-admonition, tag-wrangler, excalidraw, dataview, templater.

Caveat: counts come from a structural scan, not a full read of every note. Some of the 44 "no frontmatter" notes are probably files with a blank line before the opening `---`.

---

## 4. Architecture

```
┌──────────────────────── UI (TypeScript) ────────────────────────┐
│ tree · note creator · doctor queue · stats · settings           │
└───────────────▲──────────────── Tauri commands + events ────────┘
                │
┌───────────────┴────────────── vault-core (Rust) ────────────────┐
│ Scanner → Parser → Index ←─ Watcher                             │
│ Type Registry · Validator · Router · Stats · Safe Writer        │
└───────────────▲─────────────────────────────────────────────────┘
                │ reads/writes .md files   (Obsidian edits them too)
          Your vault + .neyrin/ config folder
```

- **Type Registry is the center.** Each type is one entry holding its color, required keys, allowed values, template, destination rule, and stats settings. Color-coding, auto-sorting, the missing-frontmatter flag, and word counts all read from it, so they cannot disagree.
- **Files are the truth.** The index is a cache and can always be rebuilt.
- **`vault-core` is a standalone library.** The desktop app is a thin shell on top. Later a command-line tool or MCP server can call the same validator so AI agents use the same rules.
- **Schema in a language-neutral file** (JSON Schema or YAML) that both Rust and TypeScript read.

---

## 5. Frontmatter handling rules

How it sits in a file: a block at the very top. The opening `---` must be the first line of the file. YAML in the middle, closing `---`, then the note body.

Observed in this vault:

- All 241 notes with frontmatter use `\n` line endings. No `\r\n`, no BOM. Handle `\r\n` anyway.
- `tags` is written inline (`tags: [a]`) in 223 notes. 15 use block lists. 104 have empty `tags: []`.
- No YAML comments in any real frontmatter block (the ones seen earlier were inside code examples). Use a formatting-preserving parser anyway.
- 18 files have no trailing newline. 36 have quoted values. Leave both alone.
- 6 files have a blank line before the opening `---`. Obsidian does not treat these as having frontmatter.

Rules for the reader and writer:

1. **Read:** find the first `---` at the very start of the file, then the next `---` on its own line, parse the YAML between them.
2. **Write:** replace only the lines between the markers. Never touch the body bytes.
3. **No frontmatter:** insert a new block plus closing `---` at the top.
4. **Preserve:** existing line endings, key order, trailing newline, and any keys the schema does not know. Never delete unknown keys.
5. **Edge cases:** a `---` horizontal rule in the body must not be mistaken for the closing marker. Duplicate keys and invalid YAML are flagged, never auto-fixed.
6. **Atomic writes:** write to a temp file, then rename over the original.
7. **Re-check before writing:** if the file changed since it was read, re-read and retry.
8. **Ignore own writes** in the file watcher so Neyrin does not loop on its own edits.
9. **Only write when something changed:** compare before saving to avoid pointless modification-time churn.

---

## 6. Requirements and how each works

### Missing-frontmatter flag (the Doctor)
Four states: none at all, missing required keys for its type, invalid values, unknown type. Where a note has no type, Neyrin suggests one from its folder and filename. An exclusion list covers files like `AGENTS.md`, `CLAUDE.md`, templates, and Excalidraw files. Fixes are automatic or half-automatic through a review queue.

### Folder and note tree
Choose one or more root folders from the UI. The tree is displayed automatically.

### Create a note
Create in any folder, from a template or manually. A UI lets you choose type and other fields. The chosen type decides the destination folder through routing rules with variables, for example `daily-log → 12 Reports/02 Daily Logs/{year}/{month}`. Routing is used only when a note is created. Neyrin does not move existing notes for now.

### Color coding
Each type has a color. Notes show their type's color. Folders are neutral until you set a color for them manually. Check contrast in light and dark themes.

### Stats
Words, characters, pages, configurable per type. Count excludes frontmatter, code blocks, and `%% comments %%`. Pages = words divided by a configurable words-per-page number.

### Types and Tags screen
- The Tag Legend becomes a real screen.
- Each type shows color, description, required keys, template, destination.
- Types can exist without being used.
- Each tag shows a description and how many notes use it.
- Tags used in notes but missing from the legend are flagged (catches typos).
- Deleting a type or tag that notes still use is blocked until those notes are moved to another type.

---

## 7. Config location

Rule: if it describes the notes, it goes in the vault. If it describes you or the app, it goes in the global folder.

**Local, in `.neyrin/` inside each vault:** types, colors, required keys, routing rules, templates, the tag legend, folder modes, stats settings.

**Global, in the app data folder:** list of known vaults and their absolute paths, window size and theme, last-open vault, optional reusable presets.

Absolute paths stay global so they do not break when the vault syncs to another machine. Add a `version` number to the schema file from the start. Validate it on load. Keep it readable text, in git on the test copy.

The plan is a main config file inside the vault that can be changed whenever needed; the details can be worked out later. Start with local config plus a global vault list only. Global defaults with per-vault overrides can wait until a second vault exists.

---

## 8. Proposed trimmed types (not yet confirmed)

25 types in use today, reduced to 12 core types. EOTT types are reserved for the novel module.

| Keep | Absorbs | Notes |
|---|---|---|
| `index` (39) | | `scope` required, will be generated |
| `project` (14) | | status: idea, queue, active, done, dropped |
| `idea` (8) | | status: idea, exploring, promoted, dropped |
| `plan` (1) | `weekly-plan` | status: draft, ready, executed, dropped |
| `resource` (21) | | |
| `study` (5) | | |
| `course` (3) | | |
| `note` (10) | | |
| `analysis` (5) | `evaluation` | verify this merge |
| `workflow` (18) | | |
| `report` (1) | `daily-report`, `weekly-report`, `monthly-report`, `quarterly-report` | new `period` key |
| `log` (47) | renamed from `daily-log` | legacy, keeps the 47 old logs valid |

**Reserved for the novel module:** `character` (19), `mechanic` (5), `summary` (21), `history` (2), `locations` (1), `navigator` (1).

`status` means different things per type (characters use alive/dead/unknown). The schema engine must give each type its own allowed values for the same key.

---

## 9. Automatic indexes

- Each note gets a one-line `description` in its frontmatter.
- Each folder gets a folder note listing its notes as `[[Note Name]] - description`.
- Sub-folders appear in the list and point to their own folder note.
- The folder note is written entirely by Neyrin.

Details:

1. **Names must stay unique.** Do not use a generic `Index.md` in every folder. Keep the `00 <Folder> Index` pattern so existing links keep working.
2. **Mark generated notes** with `generated: true` and a short "written by Neyrin" line.
3. **Write only when changed.**
4. **Notes without a description** are listed by name only and flagged by the Doctor. `description` becomes a vault-wide key for every type except generated indexes.
5. **Per-folder setting** for whether a folder gets an index. Skip read-only and hidden folders.
6. **The index does not list itself.** `scope` is filled in from the folder path.
7. **Sort order is configurable.** If alphabetical, use natural sort so `S2` comes before `S10`.
8. **Hand-written intro text:** indexes are fully generated for now and nothing is written in them by hand. A protected intro area is possible later. Renamed notes and changed descriptions flow into the index automatically on regeneration.
9. **Importing existing descriptions** from the 39 current index notes into frontmatter: not yet. Wait until Neyrin is tested and working; the filling happens after the tests.

Generated folder notes create a hub-and-spoke shape in the graph. Filter index notes out of the graph view later if wanted.

---

## 10. Protected folders and safety

Three modes per folder:

1. **Normal:** scanned, validated, writable.
2. **Read-only:** visible, never flagged, never written.
3. **Hidden:** not scanned at all (`.obsidian`, plugin folders, Excalidraw).

Bulk fixes must obey these modes. Safety layer: undo journal, snapshots before bulk writes, dry-run mode, conflict handling with Obsidian.

---

## 11. App sections to design in detail

1. **Vault Core** (Rust): scanner, parser, safe writer, watcher, index.
2. **Schema Engine:** the rulebook. Per type: required keys, allowed values, defaults, what happens when something is wrong. Also the file format for `.neyrin/`.
3. **Doctor:** finds and fixes frontmatter problems.
4. **Safety Layer:** undo, snapshots, dry-run, conflicts.
5. **Link Health:** broken links, orphans, backlinks.
6. **Index Generator:** the folder notes from section 9.
7. **Capture and Inbox:** replacement for the logging system.
8. **Tasks:** surfacing `- [ ]` items across the vault.
9. **Views and Dashboards:** replacing Bases and Dataview.
10. **Browser and Search:** file tree, preview, search, open in Obsidian.
11. **AI Bridge:** command-line or MCP interface, with `AGENTS.md` and the vault instructions generated from the schema.
12. **UI Shell and Design System:** layout, navigation, settings, driven by `Design.md`.

---

## 12. Suggested build order

1. **Schema Engine:** keys per type and the `.neyrin/` file format. The final type list is decided later, through the Types and Tags screen.
2. **Vault Core CLI** in Rust: read the vault, validate every note, print a report of missing or wrong frontmatter. No UI yet.
3. **Doctor** logic and the safe writer.
4. **Safety Layer.**
5. **Index Generator.**
6. **UI shell**, using `Design.md` tokens. Start with the Types and Tags screen, since types and tags are created through the app and not decided up front.
7. Later, once the vault is in good shape: the personal OS side (capture, tasks, views, AI bridge).

Design.md: write tokens and principles first (colors, type scale, spacing, radii, density, motion, tone of voice). Write component specs later, once the screens exist.

---

## 13. Deferred on purpose

- **Connections between notes.** Per-folder isolated connections need a detailed note-by-note analysis. Independent of Neyrin. After Neyrin is done.
- **Novel notes system for EOTT.** A module on the same core: entity types (character, location, scenario, mechanic, chapter) and relations. After the core works.
- **Rename and link rewriting.** Deliberately not built.
- **Global config defaults with per-vault overrides.** Until a second vault exists.
- **Retiring Lyorio.** The 47 daily logs stay as data. The scheduled tasks and templates are scrapped.
- **Moving notes.** Neyrin will not move existing notes for now, to avoid causing problems.
- **Personal OS side.** Capture, tasks, dashboards and the AI bridge wait until the vault itself is in good shape.
- **Importing the 39 index descriptions.** After testing.

---

## 14. Open questions

**Answered (2026-11-24):**

- Trimmed type list: to be decided once types and tags can be added and removed in Neyrin. Section 8 is a starting proposal only.
- Folder color: neutral until set manually.
- Hand-written intro in generated indexes: not now; indexes are fully generated.
- Importing existing index descriptions: not yet, after testing.
- Config location: a main file inside the vault, changeable later.
- Background languages: Java and JavaScript, plus decent C.
- Moving notes: Neyrin will not do it for now.
- `attachmentFolderPath`: already changed to `09 Attachments`.
- Testing `.neyrin/` against Obsidian's "Excluded files" setting: when there is an MVP or demo.

**Still open:**

- Check the 43 Markdown-style links `[text](file.md)` for path-based links that could break if notes ever move. Matters only if moving notes is added later.
- Move the loose files at the vault root into `09 Attachments`.

---

## 15. Gotchas to remember

- Two programs (Obsidian and Neyrin) editing the same files means atomic writes, re-check before write, and ignoring own events are mandatory from day one.
- Plugin frontmatter (Excalidraw, Longform) must never be altered. Never delete keys the schema does not know.
- Some search tools skip dot-folders by default, so an AI may not see `.neyrin/` unless `AGENTS.md` points to it.
- Name uniqueness across the vault is what makes name-based links work. Protect it on every create.
- Build and test against a copy of the vault, in git.
