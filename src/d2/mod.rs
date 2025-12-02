use std::{env::Args, fs::read_to_string};

use itertools::Itertools;

pub fn main(args: &mut Args) {
    let filename = args.next().unwrap_or("test/d2/test.csv".to_string());
    let Ok(content) = read_to_string(&filename) else {
        panic!("Could not read file {filename}");
    };

    let ranges = content.split(',').map(|range_str| {
        let (start, end): (usize, usize) = range_str
            .split('-')
            .map(|n| n.parse().unwrap())
            .collect_tuple()
            .unwrap();

        start..(end + 1)
    });

    let sum: usize = ranges
        .flatten()
        .filter(|n| {
            let num_string = n.to_string();
            let strlen = num_string.len();

            let mut substr_len = 1;
            while substr_len <= strlen / 2 {
                let substring: String = num_string.chars().take(substr_len).collect();

                let pattern = substring;
                let mut comp = pattern.clone();
                while comp.len() <= strlen {
                    comp += pattern.clone().as_str();

                    if comp == num_string {
                        return true;
                    }
                }

                substr_len += 1;
            }

            return false;
        })
        .unique()
        .sum();

    println!("{sum}")
}
