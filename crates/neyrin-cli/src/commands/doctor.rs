use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process;

use vault_core::{
    Catalog, Fix, Schema, Severity, Split, WriteOutcome, apply_fix, diagnose,
    load_schema_or_default, scan_vault, split_frontmatter, write_note,
};

pub fn run(vault_path: &str) {
    let root = Path::new(vault_path);

    let schema = load_vault_schema(root);

    let scan = match scan_vault(root, &schema) {
        Ok(result) => result,
        Err(err) => {
            eprintln!("Error scanning vault '{vault_path}': {err}");
            process::exit(1);
        }
    };

    let catalog = Catalog::from_scan(scan);
    let report = diagnose(&catalog, &schema);

    println!("Doctor report: {vault_path}");
    println!();
    println!("Summary:");
    println!("  total notes: {}", report.total_notes);
    println!("  ok:          {}", report.ok_notes);
    println!("  protected:   {}", report.protected_notes);
    println!("  with issues: {}", report.entries.len());

    if !report.counts_by_code.is_empty() {
        println!();
        println!("By issue code:");
        for (code, count) in &report.counts_by_code {
            println!("  {code:?}: {count}");
        }
    }

    if !report.by_folder.is_empty() {
        println!();
        println!("By folder:");
        for (folder, paths) in &report.by_folder {
            let label = if folder.is_empty() { "(root)" } else { folder };
            println!("  {label}: {} note(s)", paths.len());
        }
    }

    if !report.entries.is_empty() {
        println!();
        println!("Issues (errors first):");
        for entry in &report.entries {
            println!("  {} [{:?}]", entry.rel_path, entry.state);
            for issue in &entry.issues {
                let sev = match issue.severity {
                    Severity::Error => "ERROR",
                    Severity::Warning => "WARN",
                    Severity::Info => "INFO",
                };
                println!("    [{sev}] {:?}: {}", issue.code, issue.message);
            }
            for fix in &entry.fixes {
                match fix {
                    Fix::RemoveBlankLinesBefore => {
                        println!("    -> fix: remove leading blank lines before `---`");
                    }
                    Fix::AddKey { key, value } if value.is_empty() => {
                        println!("    -> fix: add empty `{key}:` for you to fill in");
                    }
                    Fix::AddKey { key, value } => {
                        println!("    -> fix: add `{key}: {value}`");
                    }
                }
            }
        }
    }
}

pub fn run_fix(vault_path: &str, note_rel_path: &str) {
    let root = Path::new(vault_path);

    let schema = load_vault_schema(root);

    let scan = match scan_vault(root, &schema) {
        Ok(result) => result,
        Err(err) => {
            eprintln!("Error scanning vault '{vault_path}': {err}");
            process::exit(1);
        }
    };

    let catalog = Catalog::from_scan(scan);
    let Some(note) = catalog.by_path(note_rel_path) else {
        eprintln!("Note not found in vault: '{note_rel_path}'");
        process::exit(1);
    };

    let report = diagnose(&catalog, &schema);
    let Some(entry) = report.entries.iter().find(|e| e.rel_path == note.rel_path) else {
        println!("No issues found for '{}'.", note.rel_path);
        return;
    };

    if entry.fixes.is_empty() {
        println!("No automatic fixes available for '{}'.", note.rel_path);
        return;
    }

    let full_path = root.join(&note.rel_path);
    let before = match fs::read_to_string(&full_path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("Error reading '{}': {err}", full_path.display());
            process::exit(1);
        }
    };

    let mut after = before.clone();
    for fix in &entry.fixes {
        after = apply_fix(&after, fix);
    }

    println!("Proposed fix for {}:", note.rel_path);
    println!("--- BEFORE ---");
    println!("{}", preview_frontmatter(&before));
    println!("--- AFTER ---");
    println!("{}", preview_frontmatter(&after));

    print!("Apply this fix? [y/N]: ");
    let _ = io::stdout().flush();

    let mut answer = String::new();
    if io::stdin().read_line(&mut answer).is_err() {
        eprintln!("Failed to read confirmation.");
        process::exit(1);
    }

    let confirmed = matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes");
    if !confirmed {
        println!("Cancelled — no files were modified.");
        return;
    }

    match write_note(root, note, &after, &schema) {
        Ok(WriteOutcome::Written) => println!("Updated '{}'.", note.rel_path),
        Ok(WriteOutcome::Unchanged) => println!("No changes needed for '{}'.", note.rel_path),
        Err(err) => {
            eprintln!("Failed to write '{}': {err}", note.rel_path);
            process::exit(1);
        }
    }
}

/// Loads the vault's own `.neyrin/schema.json`, exiting if it is missing or invalid.
/// The Doctor never judges notes by rules the user did not write.
fn load_vault_schema(root: &Path) -> Schema {
    match load_schema_or_default(root) {
        Ok((schema, true)) => schema,
        Ok((_, false)) => {
            eprintln!(
                "No .neyrin/schema.json in '{}'. The Doctor checks notes against your own schema; create one first.",
                root.display()
            );
            process::exit(1);
        }
        Err(err) => {
            eprintln!("Error loading schema: {err}");
            process::exit(1);
        }
    }
}

fn preview_frontmatter(text: &str) -> String {
    match split_frontmatter(text) {
        Split::Valid { frontmatter, .. } => format!("---\n{frontmatter}---"),
        _ => text.lines().take(8).collect::<Vec<_>>().join("\n"),
    }
}
