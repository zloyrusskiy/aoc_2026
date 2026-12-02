// https://adventofcode.com/2026/day/2

use std::collections::HashMap;
use std::sync::LazyLock;
use itertools::Itertools;
use aoc::*;

const DAY: &str = env!("CARGO_BIN_NAME");

type Input = String;

const PATTERN: &str = "roygbv";



static TRANSITIONS: LazyLock<HashMap<(char, char), u64>> = LazyLock::new(get_transition_matrix);

fn parse(s: &str) -> Input {
    s.to_string()
}

fn part1(input: &Input) -> u64 {
    count_distance(input)
}

fn part2(input: &Input) -> u64 {
    let mini_trans: HashMap<char, u64> = PATTERN.chars().map(|c| (c, TRANSITIONS[&('r', c)])).collect();
    let new_pat = input.chars().sorted_by(|a, b| mini_trans[b].cmp(&mini_trans[a]) ).collect::<String>();

    count_distance(&new_pat)
}

fn main() {
    run(DAY, parse, part1, part2);
}

fn count_distance(pattern: &String) -> u64 {
    let mut pat_cur = PATTERN.chars().next().unwrap();
    let mut distance = 0;
    for ch in pattern.chars() {
        distance += TRANSITIONS[&(pat_cur, ch)];
        pat_cur = ch;
    }

    distance
}

fn get_transition_matrix() -> HashMap<(char, char), u64> {
    let mut transition_matrix: HashMap<(char, char), u64> = HashMap::new();
    for from in PATTERN.chars().enumerate() {
        for to in PATTERN.chars().enumerate() {
            let distance = if from.0 < to.0 {
                to.0 - from.0
            } else {
                (PATTERN.len() - from.0) + to.0
            };
            transition_matrix.insert((from.1, to.1), distance as u64);
        }
    }

    transition_matrix
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Input {
        parse(load(DAY, "example"))
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(&example()), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&example()), 0);
    }
}
