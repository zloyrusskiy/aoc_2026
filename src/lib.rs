//! Shared code for the daily solutions: the runner and, over time, reusable helpers.

use std::fmt::Display;
use std::path::Path;
use std::time::Instant;
use std::{env, fs, process};

/// Runs a day's solution on `inputs/<day>/<name>.txt` and prints both answers with timings.
///
/// `name` is the first command line argument and defaults to `input`:
/// `cargo solve day01` reads `input.txt`, `cargo solve day01 example` reads `example.txt`.
pub fn run<I, A: Display, B: Display>(
    day: &str,
    parse: impl FnOnce(&'static str) -> I,
    part1: impl FnOnce(&I) -> A,
    part2: impl FnOnce(&I) -> B,
) {
    let name = env::args().nth(1).unwrap_or_else(|| "input".to_string());
    let text = try_load(day, &name).unwrap_or_else(|err| {
        eprintln!("{err}");
        process::exit(1);
    });

    println!("{day} ({name}.txt)");

    let started = Instant::now();
    let input = parse(text);
    println!("parse  [{:.2?}]", started.elapsed());

    report("part1", || part1(&input));
    report("part2", || part2(&input));
}

/// Reads `inputs/<day>/<name>.txt` with line endings normalised to `\n` and the
/// trailing newlines removed. Panics if the file is missing or empty.
///
/// The text is leaked on purpose: a solution runs once, and a `'static` input lets
/// `parse` return borrowed data (`Vec<&str>`, byte grids) without lifetime juggling.
#[track_caller]
pub fn load(day: &str, name: &str) -> &'static str {
    match try_load(day, name) {
        Ok(text) => text,
        Err(err) => panic!("{err}"),
    }
}

fn try_load(day: &str, name: &str) -> Result<&'static str, String> {
    let relative = Path::new("inputs").join(day).join(format!("{name}.txt"));
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(&relative);

    let raw = fs::read_to_string(&path)
        .map_err(|err| format!("cannot read {}: {err}", relative.display()))?;
    let text = normalize(&raw);
    if text.is_empty() {
        return Err(format!(
            "{} is empty, paste the puzzle text into it",
            relative.display()
        ));
    }

    Ok(text.leak())
}

/// Leading and inner whitespace is kept: in some puzzles it is part of the data.
fn normalize(raw: &str) -> String {
    raw.replace("\r\n", "\n").trim_end_matches('\n').to_string()
}

fn report<T: Display>(label: &str, solve: impl FnOnce() -> T) {
    let started = Instant::now();
    let answer = solve().to_string();
    let elapsed = started.elapsed();

    if answer.contains('\n') {
        println!("{label}: [{elapsed:.2?}]\n{answer}");
    } else {
        println!("{label}: {answer}  [{elapsed:.2?}]");
    }
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn converts_crlf_and_drops_trailing_newlines() {
        assert_eq!(normalize("a\r\nb\r\n\r\nc\r\n"), "a\nb\n\nc");
    }

    #[test]
    fn keeps_spaces_that_can_be_part_of_the_puzzle() {
        assert_eq!(normalize("  1 2  \n  + *  \n"), "  1 2  \n  + *  ");
    }
}
