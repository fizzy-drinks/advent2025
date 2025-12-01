mod day1;
use std::env::args;

fn main() {
    let Some(day) = args().nth(1) else {
        panic!("Usage: aoc <day> <args>");
    };

    let Ok(day) = day.parse() else {
        panic!("Usage: aoc <day> <args>");
    };

    let day_args = args().skip(2).collect();

    match day {
        1 => day1::main(day_args),
        _ => panic!("Day {} not found", day),
    };
}
