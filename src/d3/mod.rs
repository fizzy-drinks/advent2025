use std::{cmp::Ordering, env::Args, fs::read_to_string};

use itertools::Itertools;

pub fn main(args: &mut Args) {
    let filename = args.next().unwrap_or("test/d3/test.csv".to_string());
    let Ok(content) = read_to_string(&filename) else {
        panic!("Could not read file {filename}");
    };

    let sum: usize = content
        .lines()
        .map(|l| {
            let length = l.len();
            let chars: Vec<(usize, char)> = l.chars().enumerate().collect();

            let highest_ten =
                chars
                    .clone()
                    .into_iter()
                    .reduce(|(highest_i, highest), (i, char)| {
                        if i == length - 1 {
                            return (highest_i, highest);
                        }

                        match highest.to_string().cmp(&char.to_string()) {
                            Ordering::Less => (i, char),
                            _ => (highest_i, highest),
                        }
                    });

            let Some((i, highest_ten)) = highest_ten else {
                return 0;
            };

            let start = i + 1;
            let chars = chars.iter().dropping(start).map(|(_, c)| c);

            let highest_unit =
                chars.reduce(
                    |highest, next| match next.to_string().cmp(&highest.to_string()) {
                        Ordering::Greater => next,
                        _ => highest,
                    },
                );

            let Some(highest_unit) = highest_unit else {
                return 0;
            };

            let num = format!("{highest_ten}{highest_unit}");
            println!("{l} = {num}");

            num.parse().unwrap_or(0)
        })
        .sum();

    println!("\n{sum}");
}
