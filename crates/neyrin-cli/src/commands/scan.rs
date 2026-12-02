use std::collections::BTreeMap;
use std::path::Path;
use std::process;

use vault_core::{Catalog, SplitKind, load_schema_or_default, scan_vault};

pub fn run(vault_path: &str) {
    let root = Path::new(vault_path);

    let (schema, from_vault) = match load_schema_or_default(root) {
        Ok(result) => result,
        Err(err) => {
            eprintln!("Error loading schema: {err}");
            process::exit(1);
        }
    };

    let scan = match scan_vault(root, &schema) {
        Ok(result) => result,
        Err(err) => {
            eprintln!("Error scanning vault '{vault_path}': {err}");
            process::exit(1);
        }
    };

    let other_files = scan.other_files;
    let failures = scan.failures;
    let skipped_symlinks = scan.skipped_symlinks;
    let catalog = Catalog::from_scan(vault_core::ScanResult {
        notes: scan.notes,
        ..vault_core::ScanResult::default()
    });

    let mut valid = 0usize;
    let mut missing = 0usize;
    let mut blank_line_before = 0usize;
    let mut unclosed = 0usize;
    let mut yaml_errors = 0usize;
    let mut protected = 0usize;
    let mut per_folder: BTreeMap<&str, (usize, usize)> = BTreeMap::new();

    for note in catalog.notes() {
        let has_fm = matches!(note.split_kind, SplitKind::Valid);
        match note.split_kind {
            SplitKind::Valid => valid += 1,
            SplitKind::Missing => missing += 1,
            SplitKind::BlankLineBefore => blank_line_before += 1,
            SplitKind::Unclosed => unclosed += 1,
        }
        if note.yaml_error.is_some() {
            yaml_errors += 1;
        }
        if note.protected {
            protected += 1;
        }

        let top_folder = note
            .rel_path
            .split_once('/')
            .map_or("(root)", |(folder, _)| folder);
        let entry = per_folder.entry(top_folder).or_insert((0, 0));
        entry.0 += 1;
        if has_fm {
            entry.1 += 1;
        }
    }

    let without_fm = catalog.len() - valid;

    println!("Vault: {vault_path}");
    if !from_vault {
        println!("Schema: none (no .neyrin/schema.json found; only dot-folders are hidden)");
    }
    println!();
    println!("Notes:      {}", catalog.len());
    println!("  with frontmatter:    {valid}");
    println!("  without frontmatter: {without_fm}");
    println!("  protected:           {protected}");
    println!("Other files: {other_files}");
    println!("Failures:    {}", failures.len());
    println!("Symlinks skipped: {}", skipped_symlinks.len());
    println!();
    println!("By split kind:");
    println!("  valid:             {valid} (invalid YAML: {yaml_errors})");
    println!("  missing:           {missing}");
    println!("  blank-line-before: {blank_line_before}");
    println!("  unclosed:          {unclosed}");
    println!();
    println!("By top-level folder:");
    for (folder, (total, with_fm)) in per_folder {
        println!("  {folder}: {total} notes ({with_fm} with frontmatter)");
    }

    let type_counts = catalog.type_counts();
    if !type_counts.is_empty() {
        println!();
        println!("By type:");
        for (note_type, count) in type_counts {
            println!("  {note_type}: {count}");
        }
    }

    let tag_counts = catalog.tag_counts();
    if !tag_counts.is_empty() {
        println!();
        println!("By tag:");
        for (tag, count) in tag_counts {
            println!("  {tag}: {count}");
        }
    }

    print_skipped(&failures, &skipped_symlinks);
}

fn print_skipped(failures: &[vault_core::ScanFailure], skipped_symlinks: &[String]) {
    if !failures.is_empty() {
        println!();
        println!("Read failures:");
        for failure in failures {
            println!("  {}: {}", failure.rel_path, failure.error);
        }
    }

    if !skipped_symlinks.is_empty() {
        println!();
        println!("Skipped symlinks (not followed):");
        for path in skipped_symlinks {
            println!("  {path}");
        }
    }
}
