mod dial;
use std::{env::Args, fs::read_to_string};

use dial::Dial;

pub fn main(args: &mut Args) {
    let filename = args.next().unwrap();
    let content = read_to_string(filename).unwrap();

    let mut dial = Dial::new();

    let rotations = content.lines().map(|line| line.into());
    rotations.for_each(|r| dial.rotate(r));
}
