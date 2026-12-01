//! `cargo new-day <N>` creates `src/bin/dayNN.rs` and `inputs/dayNN/{example,input}.txt`.
//! Existing files are never overwritten.

use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::process::ExitCode;

const TEMPLATE: &str = include_str!("day.rs.tpl");

fn main() -> ExitCode {
    let day = std::env::args()
        .nth(1)
        .and_then(|arg| arg.parse::<u32>().ok())
        .filter(|day| (1..=25).contains(day));
    let Some(day) = day else {
        eprintln!("usage: cargo new-day <day 1..=25>");
        return ExitCode::from(2);
    };

    let name = format!("day{day:02}");
    let files = [
        (
            format!("src/bin/{name}.rs"),
            TEMPLATE.replace("{{DAY}}", &day.to_string()),
        ),
        (format!("inputs/{name}/example.txt"), String::new()),
        (format!("inputs/{name}/input.txt"), String::new()),
    ];

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (relative, content) in files {
        match create(&root.join(&relative), &content) {
            Ok(()) => println!("created  {relative}"),
            Err(err) if err.kind() == ErrorKind::AlreadyExists => println!("exists   {relative}"),
            Err(err) => {
                eprintln!("cannot create {relative}: {err}");
                return ExitCode::FAILURE;
            }
        }
    }

    println!("https://adventofcode.com/2026/day/{day}");
    ExitCode::SUCCESS
}

fn create(path: &Path, content: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    File::create_new(path)?.write_all(content.as_bytes())
}
