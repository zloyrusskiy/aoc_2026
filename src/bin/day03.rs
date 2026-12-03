// https://adventofcode.com/2026/day/3

use aoc::*;

const DAY: &str = env!("CARGO_BIN_NAME");

type Input = Vec<Vec<char>>;

fn parse(s: &str) -> Input {
    s.lines().map(|line| line.chars().collect()).collect()
}

fn part1(input: &Input) -> u64 {
    let rows = input.len();
    let cols = input[0].len();

    let mut res = 0;
    for i in 0..rows {
        for j in 0..cols {
            if input[i][j] == '#' {
                for width in 1..(rows - i) {
                    if i + width < rows
                        && j + width < cols
                        && input[i + width][j] == '#'
                        && input[i][j + width] == '#'
                        && input[i + width][j + width] == '#'
                    {
                        res += 1;
                    }
                }
            }
        }
    }

    res
}

fn part2(input: &Input) -> u64 {
    let rows = input.len();
    let cols = input[0].len();

    let mut res = 0;
    for i in 0..rows {
        for j in 0..cols {
            if input[i][j] == '#' {
                for width in 1..(rows - j) {
                    for d in 0..width {
                        let rest = width - d;
                        if i >= d
                            && i + rest < rows
                            && j + rest < cols
                            // right top
                            && input[i - d][j + rest] == '#'
                            // right bottom
                            && input[i - d + rest][j + width] == '#'
                            // left bottom
                            && input[i + rest][j + d] == '#'
                        {
                            res += 1;
                        }
                    }

                }
            }
        }
    }

    res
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
        assert_eq!(part1(&example()), 5);
    }

    fn check_part1(maps: &[&str], expected: u64) {
        for map in maps {
            assert_eq!(part1(&parse(map)), expected, "map:\n{map}");
        }
    }

    #[test]
    fn part1_one_square() {
        check_part1(
            &[
                "#...#\n.....\n.....\n.....\n#...#",
                ".#..#\n.....\n.....\n.#..#\n.....",
                ".....\n.....\n.##..\n.##..\n.....",
                "#.###\n.##.#\n##.##\n.#.#.\n.##.#",
            ],
            1,
        );
    }

    #[test]
    fn part1_two_squares() {
        check_part1(
            &[
                "#..#\n.##.\n.##.\n#..#",
                "#...#\n.....\n..#.#\n.....\n#.#.#",
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
                ".##..\n.##.#\n.....\n#.##.\n..##.",
            ],
            2,
        );
    }

    #[test]
    fn part1_five_squares() {
        check_part1(&["#.#.#\n.....\n#.#.#\n.....\n#.#.#"], 5);
    }

    #[test]
    fn part1_thirty_squares() {
        check_part1(&["#####\n#####\n#####\n#####\n#####"], 30);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&example()), 6);
    }

    fn check_part2(maps: &[&str], expected: u64) {
        for map in maps {
            assert_eq!(part2(&parse(map)), expected, "map:\n{map}");
        }
    }

    #[test]
    fn part2_one_square() {
        check_part2(
            &[
                "#...#\n.....\n.....\n.....\n#...#",
                ".#...\n....#\n.....\n#....\n...#.",
                "..#..\n.....\n#...#\n.....\n..#..",
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
            ],
            1,
        );
    }

    #[test]
    fn part2_six_squares() {
        check_part2(
            &[
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
            ],
            6,
        );
    }

    #[test]
    fn part2_five_squares() {
        check_part2(&["#.###\n.##.#\n##.##\n.#.#.\n.##.#"], 5);
    }

    #[test]
    fn part2_196_squares() {
        check_part2(
            &["#######\n#######\n#######\n#######\n#######\n#######\n#######"],
            196,
        );
    }
}
