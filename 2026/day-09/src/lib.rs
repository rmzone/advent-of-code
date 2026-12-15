use std::fmt::Display;
use common::square_grid::SquareGrid;

pub mod part1;
pub mod part2;

#[repr(u8)]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Default)]
pub enum Trace {
    #[default]
    None,
    Damaged,     // .
    Obstruction, // #
    Vertical,    // |
    Horizontal,  // -
    BelowRight,  // F
    BelowLeft,   // 7
    AboveRight,  // L
    AboveLeft,   // J
}

impl Display for Trace {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        match self {
            Trace::None => write!(fmt, " "),
            Trace::Obstruction => write!(fmt, "#"),
            Trace::Damaged => write!(fmt, "."),
            Trace::Vertical =>  write!(fmt, "|"),
            Trace::Horizontal => write!(fmt, "-"),
            Trace::BelowRight =>  write!(fmt, "F"),
            Trace::BelowLeft =>  write!(fmt, "7"),
            Trace::AboveRight =>  write!(fmt, "L"),
            Trace::AboveLeft =>  write!(fmt, "J"),
        }
    }
}

pub fn parse_input(input: &str) -> SquareGrid<Trace> {
    let size = input.lines().count();
    let mut grid = SquareGrid::new(size);
    let mut y = 0;

    for line in input.lines() {
        let mut x = 0;
        for c in line.chars() {
            match c {
                '.' => grid[(x, y)] = Trace::Damaged,
                '#' => grid[(x, y)] = Trace::Obstruction,
                '|' => grid[(x, y)] = Trace::Vertical,
                '-' => grid[(x, y)] = Trace::Horizontal,
                'F' => grid[(x, y)] = Trace::BelowRight,
                '7' => grid[(x, y)] = Trace::BelowLeft,
                'L' => grid[(x, y)] = Trace::AboveRight,
                'J' => grid[(x, y)] = Trace::AboveLeft,
                _ => unreachable!(),
            };
            x += 1;
        }
        y += 1;
    }

    grid
}
