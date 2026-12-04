mod days;
mod util;

//use std::fmt::Display;
use std::time::Instant;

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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let day: u8 = args
        .first()
        .map_or_else(|| panic!("usage: aoc <day> [part]"), |d| d.parse().unwrap());
    let part = args.get(1).and_then(|p| p.parse().ok());

    let input = std::fs::read_to_string(format!("inputs/day{day:02}.txt")).unwrap();

    for p in part.map_or(vec![1, 2], |p| vec![p]) {
        let t = Instant::now();
        let ans = run(day, p, &input);
        println!("day {day:02} part {p}: {ans}  ({:?})", t.elapsed());
    }
}
