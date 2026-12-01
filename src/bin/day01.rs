// https://adventofcode.com/2026/day/1

use itertools::Itertools;
use aoc::*;

const DAY: &str = env!("CARGO_BIN_NAME");

type Input = Vec<u64>;

fn parse(s: &str) -> Input {
    s.lines().map(|line| line.to_string().parse::<u64>().unwrap()).collect()
}

fn part1(input: &Input) -> u64 {
    let counted = input.iter().counts_by(|s| s);
    counted.iter().sorted_by(|a, b| b.1.cmp(&a.1))
        .take(3)
        .map(|(&&n, _)| n)
        .reduce(|a, b| a * b)
        .unwrap()
}

fn part2(input: &Input) -> u64 {
    let counted = input.iter().counts_by(|s| s);
    counted.iter().sorted_by(|a, b| a.1.cmp(&b.1))
        .take(3)
        .map(|(&&n, _)| n)
        .reduce(|a, b| a * b)
        .unwrap()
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
        assert_eq!(part1(&example()), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&example()), 0);
    }
}
