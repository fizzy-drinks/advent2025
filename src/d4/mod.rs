use std::{
    env::Args,
    fmt::{Display, Error, Formatter},
    fs::read_to_string,
};

const MAX_USED_ADJACENT_CELLS: usize = 3;

enum Cell {
    Empty,
    Used,
}

impl Clone for Cell {
    fn clone(&self) -> Cell {
        match self {
            Cell::Empty => Cell::Empty,
            Cell::Used => Cell::Used,
        }
    }
}

impl PartialEq for Cell {
    fn eq(&self, other: &Cell) -> bool {
        match (self, other) {
            (Cell::Empty, Cell::Empty) => true,
            (Cell::Used, Cell::Used) => true,
            _ => false,
        }
    }
}

impl Display for Cell {
    fn fmt(&self, formatter: &mut Formatter) -> Result<(), Error> {
        formatter.write_str(match self {
            Cell::Empty => ".",
            Cell::Used => "@",
        })
    }
}

struct Grid {
    data: Vec<Vec<Cell>>,
}

impl Grid {
    pub fn adjacent(&self, x: usize, y: usize) -> Grid {
        let rows = ((y.cast_signed() - 1)..(y.cast_signed() + 2)).filter(|y| *y >= 0);
        let cols = ((x.cast_signed() - 1)..(x.cast_signed() + 2)).filter(|x| *x >= 0);

        let rows: Vec<Vec<Cell>> = rows
            .filter_map(|y| self.data.iter().nth(y.cast_unsigned()))
            .map(|row| {
                cols.clone()
                    .filter_map(|x| row.iter().nth(x.cast_unsigned()).map(|x| (*x).clone()))
                    .collect()
            })
            .collect();

        Grid { data: rows }
    }

    pub fn count_used(&self) -> usize {
        self.data
            .iter()
            .flat_map(|row| row.iter().filter(|cell| **cell == Cell::Used))
            .count()
    }

    pub fn cell_used(&self, x: usize, y: usize) -> bool {
        self.data
            .iter()
            .nth(y)
            .and_then(|row| row.iter().nth(x))
            .filter(|cell| **cell == Cell::Used)
            .is_some()
    }

    pub fn cell_accessible(&self, x: usize, y: usize) -> bool {
        self.cell_used(x, y) && self.adjacent(x, y).count_used() <= MAX_USED_ADJACENT_CELLS + 1
    }

    pub fn count_accessible(&self) -> usize {
        self.data
            .iter()
            .enumerate()
            .map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter(|(x, _cell)| self.cell_accessible(*x, y))
                    .count()
            })
            .sum()
    }

    pub fn remove_accessible(&self) -> Grid {
        let new_cells = self
            .data
            .iter()
            .enumerate()
            .map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .map(|(x, cell)| {
                        if self.cell_accessible(x, y) {
                            return Cell::Empty;
                        }

                        cell.clone()
                    })
                    .collect()
            })
            .collect();

        Grid { data: new_cells }
    }
}

impl From<&str> for Grid {
    fn from(input: &str) -> Grid {
        let data: Vec<Vec<String>> = input
            .lines()
            .map(|l| l.chars().map(|chr| chr.to_string()).collect())
            .collect();

        let data: Vec<Vec<Cell>> = data
            .iter()
            .map(|row| {
                row.iter()
                    .map(|str| match str.as_str() {
                        "@" => Cell::Used,
                        _ => Cell::Empty,
                    })
                    .collect()
            })
            .collect();

        Grid { data }
    }
}

impl Display for Grid {
    fn fmt(&self, formatter: &mut Formatter) -> Result<(), Error> {
        let joined = self
            .data
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| match cell {
                        Cell::Empty => ".",
                        Cell::Used => "@",
                    })
                    .collect::<Vec<&str>>()
                    .join("")
            })
            .collect::<Vec<String>>()
            .join("\n");

        formatter.write_str(joined.as_str())
    }
}

pub fn main(args: &mut Args) {
    let filename = args.next().unwrap_or("test/d4/test.csv".to_string());
    let Ok(content) = read_to_string(&filename) else {
        panic!("Could not read file {filename}");
    };

    let content = content.trim();
    let mut grid: Grid = content.into();

    let used = grid.count_used();

    while grid.count_accessible() > 0 {
        grid = grid.remove_accessible();
    }

    println!("{grid}");

    let inaccessible = grid.count_used();
    let removed = used - inaccessible;

    println!("{removed}")
}
