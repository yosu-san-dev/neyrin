use std::env;
use std::fs;
use std::process;

use vault_core::{Split, parse_yaml, split_frontmatter};

fn main() {
    let Some(path) = env::args().nth(1) else {
        eprintln!("Usage: neyrin <path-to-note>");
        process::exit(1);
    };

    let content = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("Error reading file '{path}': {e}");
            process::exit(1);
        }
    };

    match split_frontmatter(&content) {
        Split::Valid {
            frontmatter,
            body,
            line_ending,
            has_bom,
            ..
        } => {
            println!(
                "valid frontmatter: {} lines, body: {} lines (line_ending: {line_ending:?}, bom: {has_bom})",
                frontmatter.lines().count(),
                body.lines().count()
            );
            match parse_yaml(frontmatter) {
                Ok(parsed) => {
                    let keys: Vec<&str> = parsed.keys().collect();
                    println!("keys: {keys:?}");
                }
                Err(err) => {
                    eprintln!("YAML error: {err}");
                    process::exit(1);
                }
            }
        }
        Split::Missing => println!("no frontmatter"),
        Split::BlankLineBefore => println!("blank line before frontmatter"),
        Split::Unclosed => println!("unclosed frontmatter"),
    }
}
