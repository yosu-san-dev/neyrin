mod commands;

use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.as_slice() {
        [cmd, path] if cmd == "check" => commands::check::run(path),
        [cmd, vault] if cmd == "scan" => commands::scan::run(vault),
        [cmd, vault] if cmd == "doctor" => commands::doctor::run(vault),
        [cmd, vault, flag, note] if cmd == "doctor" && flag == "--fix" => {
            commands::doctor::run_fix(vault, note);
        }
        [cmd, vault, folder] if cmd == "index" => commands::index::run(vault, folder),
        _ => {
            eprintln!("Usage:");
            eprintln!("  neyrin check <path-to-note>");
            eprintln!("  neyrin scan <path-to-vault>");
            eprintln!("  neyrin doctor <path-to-vault>");
            eprintln!("  neyrin doctor <path-to-vault> --fix <note-rel-path>");
            eprintln!("  neyrin index <path-to-vault> <folder>");
            process::exit(1);
        }
    }
}
