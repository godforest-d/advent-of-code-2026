use aoc_common::timed;
use std::{env, fs, time::Instant};

fn main() {
    let args: Vec<String> = env::args().collect();
    let Some(day) = args.get(1).and_then(|s| s.parse::<u8>().ok()) else {
        eprintln!("usage: aoc <day> [input-path]");
        std::process::exit(2);
    };
    let defauft_path = &format!("day{:02}/input/input.txt", day);
    let path = args.get(2).map(String::as_str).unwrap_or(defauft_path);
    let input = fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("cannot read {path}: {e}");
        std::process::exit(1);
    });

    println!("day {day:02}");
    let t0 = Instant::now();
    match day {
        1 => {
            timed("part 1", || day01::part1(&input).to_string());
            timed("part 2", || day01::part2(&input).to_string());
        }
        2 => {
            timed("part 1", || day02::part1(&input).to_string());
            timed("part 2", || day02::part2(&input).to_string());
        }
        _ => eprintln!("day {day} not implemented yet"),
    }
    println!("total   [{:.3?}]", t0.elapsed());
}
