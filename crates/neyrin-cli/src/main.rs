use std::env;
use std::fs;
use vault_core::frontmatter::split_frontmatter;

/*
cargo run -p neyrin-cli -- C:\Code Files\Neyrin\subject.md
cargo run -p neyrin-cli -- "C:\Code Files\Neyrin\subject.md"
*/
fn main() {
    let Some(path) = env::args().nth(1) else {
        println!("Usage: neyrin-cli <path-to-note>");
        return;
    };

    let content = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) => {
            println!("Error reading file '{}': {}", path, e);
            return;
        }
    };
    /*

    for (index, line) in content.lines().enumerate().take(5) {
        println!("{}: {}", index + 1, line);
    }
    let total_lines = content.lines().count();

    */

    match split_frontmatter(&content) {
        (Some(fm), body) => {
            println!(
                "frontmatter: {} lines, body: {} lines",
                fm.lines().count(),
                body.lines().count()
            );
        }
        (None, _) => {
            println!("no frontmatter");
        }
    }
}
