use std::{fs::read_to_string, str::Chars};

fn pipe(filename: &str, f: impl FnMut(&str)) {
    let Ok(content) = read_to_string(filename) else {
        panic!("File {} not found", filename);
    };

    content.lines().for_each(f);
}

fn direction(chars: &mut impl Iterator<Item = char>) -> i32 {
    let Some(direction) = chars.next() else {
        panic!("Failed to parse direction: empty line");
    };

    if direction != 'R' && direction != 'L' {
        panic!(
            "Failed to parse direction {}: unrecognized character",
            direction
        );
    }

    if direction == 'R' { 1 } else { -1 }
}

fn steps(chars: Chars) -> i32 {
    match chars.as_str().parse::<i32>() {
        Ok(steps) => steps,
        _ => panic!(
            "Failed to parse line {}: characters 2 and up must be digits",
            chars.as_str()
        ),
    }
}

fn rotate(position: i32, delta: i32) -> i32 {
    let mut new_pos = delta + position;
    while new_pos < 0 {
        new_pos = 100 + new_pos;
    }

    while new_pos > 99 {
        new_pos = new_pos - 100;
    }

    println!("{},{},{}", position, delta, new_pos);

    new_pos
}

pub fn main(args: Vec<String>) {
    let filename = args[0].as_str();

    let mut position = 50;
    let mut lineno = 0;
    let mut hits = 0;

    pipe(filename, |line| {
        lineno += 1;
        let mut chars = line.chars();

        let direction = direction(&mut chars);
        let steps = steps(chars);

        position = rotate(position, steps * direction);
        if position == 0 {
            hits += 1;
        }

        println!("{}", hits);
    });
}
