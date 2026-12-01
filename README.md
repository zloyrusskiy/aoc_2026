# https://adventofcode.com/2026

## workflow

```sh
cargo new-day 1             # src/bin/day01.rs + inputs/day01/{example,input}.txt
cargo test --bin day01      # check against inputs/day01/example.txt
cargo solve day01           # run on inputs/day01/input.txt
cargo solve day01 example   # run on any other inputs/day01/<name>.txt
```

Shared helpers go to `src/lib.rs`, the day template is `tools/day.rs.tpl`.
