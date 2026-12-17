use std::collections::VecDeque;
use std::fmt::Display;
use tracing::info;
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

pub fn print_traces(board: & SquareGrid<Trace>) -> usize {
    let size = board.size();
    let mut time = 0;
    let base_factor = 1;

    for y in 0..size {
        for x in 0..size {
            let factor = base_factor + x * 1000 + y;
            let trace = board[(x, y)];
            match trace {
                Trace::None => continue,
                Trace::Damaged | Trace::Obstruction => {}
                Trace::Vertical => time += 2 * factor,
                Trace::Horizontal => time += 3 * factor,
                Trace::BelowRight =>  time += 5 * factor,
                Trace::BelowLeft =>  time += 7 * factor,
                Trace::AboveRight =>  time += 11 * factor,
                Trace::AboveLeft =>  time += 13 * factor,
            }
        }
    }

    time
}

pub fn fix_traces(board: &mut SquareGrid<Trace>) {
    let size = board.size();
    let mut queue = VecDeque::new();

    // add all damaged traces to the queue
    for y in 0..size {
        for x in 0..size {
            let current = board[(x, y)];
            if current != Trace::Damaged {
                continue;
            }
            queue.push_back((x, y));
        }
    }

    info!("Damaged: `{}`", queue.len());

    // add a sentinel so we do not infinite loop
    queue.push_back((usize::MAX, usize::MAX));

    // add counts to know how many iterations
    // keep track if we changed anything during an iteration
    // if we did not then do not add the sentinel
    let mut iter_count = 0;
    let mut any_changed = false;

    while let Some((x, y)) = queue.pop_front() {
        if x == usize::MAX && y == usize::MAX {
            iter_count += 1;
            if any_changed {
                any_changed = false;
                queue.push_back((usize::MAX, usize::MAX));
                continue;
            } else {
                break;
            }
        }

        if !fix_trace((x, y), board) {
            queue.push_back((x, y));
        } else {
            any_changed = true;
        }
    }

    info!("iters: `{}`", iter_count);
}

fn fix_trace(location: (usize, usize), board: &mut SquareGrid<Trace>) -> bool {
    let left = if location.0 == 0 { Trace::None } else { board[(location.0 - 1, location.1)] };
    let right = board[(location.0 + 1, location.1)];
    let up = if location.1 == 0 { Trace::None } else { board[(location.0, location.1 - 1)] };
    let down = board[(location.0, location.1 + 1)];

    // determine what connections are available
    let can_use_left = left != Trace::None && matches!(left, Trace::Horizontal | Trace::BelowRight | Trace::AboveRight);
    let can_use_right = right != Trace::None && matches!(right, Trace::Horizontal | Trace::BelowLeft | Trace::AboveLeft);
    let can_use_up = up != Trace::None && matches!(up, Trace::Vertical | Trace::BelowRight | Trace::BelowLeft);
    let can_use_down = down != Trace::None && matches!(down, Trace::Vertical | Trace::AboveRight | Trace::AboveLeft);
    let can_use_count = vec![can_use_left, can_use_right, can_use_up, can_use_down].iter().filter(|&&x| x).count();

    // case 0: empty corners
    if left == Trace::None && up == Trace::None {
        board[(location.0, location.1)] = Trace::BelowRight;
        return true;
    }

    if right == Trace::None && up == Trace::None {
        board[(location.0, location.1)] = Trace::BelowLeft;
        return true;
    }

    if left == Trace::None && down == Trace::None {
        board[(location.0, location.1)] = Trace::AboveRight;
        return true;
    }

    if right == Trace::None && down == Trace::None {
        board[(location.0, location.1)] = Trace::AboveLeft;
        return true;
    }

    // case 1: we have exactly two traces to connect to
    if can_use_count == 2 {
        if can_use_left && can_use_right {
            board[(location.0, location.1)] = Trace::Horizontal;
        } else if can_use_up && can_use_down {
            board[(location.0, location.1)] = Trace::Vertical;
        } else if can_use_left && can_use_down {
            board[(location.0, location.1)] = Trace::BelowLeft;
        } else if can_use_right && can_use_down {
            board[(location.0, location.1)] = Trace::BelowRight;
        } else if can_use_left && can_use_up {
            board[(location.0, location.1)] = Trace::AboveLeft;
        } else if can_use_right && can_use_up {
            board[(location.0, location.1)] = Trace::AboveRight;
        } else {
            unreachable!();
        }

        return true;
    }

    // case 2: determine what connections are available. add damaged to can_use_ (this will ignore any obstructions)
    let can_slot_left = can_use_left || left == Trace::Damaged;
    let can_slot_right = can_use_right || right == Trace::Damaged;
    let can_slot_up = can_use_up || up == Trace::Damaged;
    let can_slot_down = can_use_down || down == Trace::Damaged;
    let can_slot_count =  vec![can_slot_left, can_slot_right, can_slot_up, can_slot_down].iter().filter(|&&x| x).count();

    // we have two possible connections
    if can_slot_count == 2 {
        // info!("{:?} l:{}, r:{}, u:{}, d:{}", location, can_slot_left, can_slot_right, can_slot_up, can_slot_down);
        if can_slot_left && can_slot_right {
            board[(location.0, location.1)] = Trace::Horizontal;
        } else if can_slot_up && can_slot_down {
            board[(location.0, location.1)] = Trace::Vertical;
        } else if can_slot_left && can_slot_down {
            board[(location.0, location.1)] = Trace::BelowLeft;
        } else if can_slot_right && can_slot_down {
            board[(location.0, location.1)] = Trace::BelowRight;
        } else if can_slot_left && can_slot_up {
            board[(location.0, location.1)] = Trace::AboveLeft;
        } else if can_slot_right && can_slot_up {
            board[(location.0, location.1)] = Trace::AboveRight;
        } else {
            unreachable!();
        }

        return true;
    }

    false // true means fixed, false means it needs to go back into the queue
}
