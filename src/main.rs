mod days;
mod util;

//use std::fmt::Display;
use clap::Parser;
use std::time::Instant;

/// Advent of Code 2026 solutions
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Day to run
    #[arg(value_parser = clap::value_parser!(u8).range(1..=25))]
    day: u8,

    /// Part to run (runs both if omitted)
    #[arg(value_parser = clap::value_parser!(u8).range(1..=2))]
    part: Option<u8>,
}

fn run(day: u8, part: u8, input: &str) -> String {
    macro_rules! dispatch {
        ($($d:literal => $m:ident),* $(,)?) => {
            match (day, part) {
                $(($d, 1) => days::$m::part1(input).to_string(),
                ($d, 2) => days::$m::part2(input).to_string(),)*
                _ => panic!("no solution for day {day} part {part}"),
            }
        }
    }
    dispatch! { 1 => day01, 2 => day02 }
}

fn main() {
    let Cli { day, part } = Cli::parse();

    let path = format!("inputs/day{day:02}.txt");
    let input =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {path}: {e}"));

    for p in part.map_or(vec![1, 2], |p| vec![p]) {
        let t = Instant::now();
        let ans = run(day, p, &input);
        println!("day {day:02} part {p}: {ans}  ({:?})", t.elapsed());
    }
}
