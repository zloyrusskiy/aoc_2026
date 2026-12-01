// https://adventofcode.com/2026/day/{{DAY}}

use aoc::*;

const DAY: &str = env!("CARGO_BIN_NAME");

type Input = Vec<String>;

fn parse(s: &str) -> Input {
    s.lines().map(|line| line.to_string()).collect()
}

fn part1(input: &Input) -> u64 {
    todo!()
}

fn part2(input: &Input) -> u64 {
    todo!()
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
