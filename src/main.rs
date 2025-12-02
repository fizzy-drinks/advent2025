mod dial;
use std::{env::args, fs::read_to_string};

use dial::Dial;

fn main() {
    let filename = args().skip(1).next().unwrap();
    let content = read_to_string(filename).unwrap();

    let mut dial = Dial::new();

    let rotations = content.lines().map(|line| line.into());
    rotations.for_each(|r| dial.rotate(r));
}
