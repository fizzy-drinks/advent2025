use std::{cmp::Ordering, env::Args, fs::read_to_string};

use itertools::Itertools;

const SUBSTR_SIZE: usize = 12;

pub fn main(args: &mut Args) {
    let filename = args.next().unwrap_or("test/d3/test.csv".to_string());
    let Ok(content) = read_to_string(&filename) else {
        panic!("Could not read file {filename}");
    };

    let sum = content
        .lines()
        .map(|l| {
            if l.len() <= SUBSTR_SIZE {
                return l.parse::<usize>().unwrap();
            }

            let mut highest_substring: Vec<(usize, char)> = l
                .chars()
                .enumerate()
                .collect::<Vec<(usize, char)>>()
                .iter()
                .rev()
                .take(SUBSTR_SIZE)
                .map(|(i, chr)| (*i, *chr))
                .rev()
                .collect();

            let mut start = 0;
            for (i, chr) in &mut highest_substring {
                let possible_digits = l.chars().enumerate().dropping(start).take(*i + 1 - start);
                let highest = possible_digits.reduce(|(hi_i, hi), (nx_i, nx)| match hi.cmp(&nx) {
                    Ordering::Less => (nx_i, nx),
                    _ => (hi_i, hi),
                });

                match highest {
                    None => continue,
                    Some((hi_i, hi)) => {
                        start = hi_i + 1;

                        *i = hi_i;
                        *chr = hi;
                    }
                }
            }

            let highest_substring: String =
                highest_substring.iter().map(|(_i, chr)| *chr).collect();

            println!("{l}: {highest_substring}");

            highest_substring.parse().unwrap()
        })
        .sum::<usize>();

    println!("\n{sum}")
}
