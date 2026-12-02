use std::path::Path;
use std::process;

use vault_core::{
    Catalog, WriteOutcome, generate_folder_index, load_schema_or_default, scan_vault,
};

pub fn run(vault_path: &str, folder: &str) {
    let root = Path::new(vault_path);

    let (schema, _) = match load_schema_or_default(root) {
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

    let catalog = Catalog::from_scan(scan);
    match generate_folder_index(root, folder, &catalog, &schema) {
        Ok(generated) => match generated.outcome {
            WriteOutcome::Written => println!("Wrote index: {}", generated.rel_path),
            WriteOutcome::Unchanged => println!("Index already up to date: {}", generated.rel_path),
        },
        Err(err) => {
            eprintln!("Error generating index for '{folder}': {err}");
            process::exit(1);
        }
    }
}
