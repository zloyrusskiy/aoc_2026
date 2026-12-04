// https://adventofcode.com/2026/day/4

use std::collections::{HashMap, HashSet};
use aoc::*;

const DAY: &str = env!("CARGO_BIN_NAME");

type Input = Vec<String>;

fn parse(s: &str) -> Input {
    s.lines().map(|line| line.to_string()).collect()
}

fn part1(input: &Input) -> u64 {
    input.iter().map(|l| solve_pattern(l)).sum()
}

fn solve_pattern(pat: &String) -> u64 {
    let color_positions: HashMap<char, Vec<usize>> = pat.chars()
        .enumerate()
        .filter(|(_, c)| *c != '?')
        .fold(HashMap::new(), |mut acc, (i, c)| {
            acc.entry(c).and_modify(|v| v.push(i)).or_insert(vec![i]);
            acc
        });

    if color_positions.is_empty() {
        return 1;
    }

    'outer: for l in color_positions.keys().len()..pat.len() {
        let mut occupied = HashSet::new();
        for (_, positions) in color_positions.iter() {
            let positions_in_subpattern = positions.iter().map(|p| *p % l).collect::<HashSet<_>>();
            if positions_in_subpattern.is_disjoint(&occupied) {
                occupied.extend(positions_in_subpattern);
            } else {
                continue 'outer;
            }
        }

        return l as u64;
    }

    pat.len() as u64
}

fn part2(input: &Input) -> u64 {
    let single_line = input.concat();
    solve_pattern(&single_line)
}


fn main() {
    run(DAY, parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Input {
        parse(load(DAY, "example"))
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(&example()), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&example()), 0);
    }
}
