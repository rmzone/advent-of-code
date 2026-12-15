use std::collections::VecDeque;
use common::custom_error::Result;
use tracing::info;
use common::square_grid::SquareGrid;
use crate::{parse_input, Trace};

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<String> {
    let mut board = parse_input(input.trim());
    let size = board.size();

    // step 1: fix broken traces
    fix_traces(&mut board);

    // step 2: calculate time to print
    let time = print_traces(&board);

    info!("\n{}", board);

    Ok(time.to_string())
}

fn fix_traces(board: &mut SquareGrid<Trace>) {
    let size = board.size();
    let mut queue = VecDeque::new();

    // add all damaged traces to the queue
    for y in 0..size {
        for x in 0..size {
            let current = board[(x, y)];
            if current != Trace::Damaged {
                continue;
            }

            // try to push back if we initially try and do not have enought info
            if !fix_trace((x, y), board, size) {
                queue.push_back((x, y));
            }
        }
    }

    info!("Damaged: `{}`", queue.len());

    while let Some((x, y)) = queue.pop_front() {
        fix_trace((x, y), board, size);
        // {
        //     queue.push_back((x, y));
        // }
    }
}

// I think the key is if a Trace can have multiple values, do nothing and return true
// if we cannot determine a value, return false and re-queue for later
// assume we will be able to exit at the end
// may need a look ahead to determine if something can be added
fn fix_trace(location: (usize, usize), board: &mut SquareGrid<Trace>, size: usize) -> bool {
    let left = if location.0 == 0 { Trace::None } else { board[(location.0 - 1, location.1)] };
    let right = board[(location.0 + 1, location.1)];
    let up = if location.1 == 0 { Trace::None } else { board[(location.0, location.1 - 1)] };
    let down = board[(location.0, location.1 + 1)];

    let damaged = count_dammaged_surrounding(left, right, up, down);

    if damaged >= 3 {
        // too many options so not able to repair
        // info!("Not able to repair: {:?}", location);
        return true;
    }

    // case 0: corners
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

    // case: 1 left edge
    if left == Trace::None {
        if damaged > 1 {
            return false;
        }

        if up == Trace::BelowRight {
            board[(location.0, location.1)] = Trace::AboveRight;
            return true;
        }

        if down == Trace::AboveRight {
            board[(location.0, location.1)] = Trace::BelowRight;
            return true;
        }
    }

    // case 2: left 'F' or 'L'
    if left == Trace::BelowRight || left == Trace::AboveRight {
        // if damaged >= 2 {
        //     return false; // not enough info yet
        // }

        if right == Trace::BelowLeft || right == Trace::AboveLeft {
            board[(location.0, location.1)] = Trace::Horizontal;
        } else if right == Trace::Damaged {
            return false;
        } else if down == Trace::BelowRight {
            board[(location.0, location.1)] = Trace::Horizontal;
        }
    }

    // case x: right 'F'
    if right == Trace::BelowRight && left == Trace::Damaged {
        board[(location.0, location.1)] = Trace::AboveLeft;
    }

    // case 3: left '7'
    // go to right recursively until we hit the end or hit something
    if left == Trace::BelowLeft {
        if down == Trace::Vertical {
            board[(location.0, location.1)] = Trace::BelowRight;
        }
    }

    // case4: left or right is '#'
    // go to right recursively until we hit the end or hit something
    if right == Trace::Obstruction {
        if up == Trace::None {
            board[(location.0, location.1)] = Trace::BelowLeft;
        } else if down == Trace::Vertical {
            board[(location.0, location.1)] = Trace::BelowRight;
        } else if down == Trace::None {
            board[(location.0, location.1)] = Trace::AboveLeft;
        }
    }

    if left == Trace::Obstruction {
        if up == Trace::None {
            board[(location.0, location.1)] = Trace::BelowRight;
        } else if down == Trace::Vertical {
            board[(location.0, location.1)] = Trace::BelowLeft;
        } else if down == Trace::None {
            board[(location.0, location.1)] = Trace::AboveRight;
        }
    }

    true // true means fixed, false means it need to go back into the queue

}

fn count_dammaged_surrounding(left: Trace, right: Trace, up: Trace, down: Trace) -> usize {
    let mut count = 0;

    if left == Trace::Damaged {
        count +=1;
    }

    if right == Trace::Damaged {
        count +=1;
    }

    if up == Trace::Damaged {
        count +=1;
    }

    if down == Trace::Damaged {
        count +=1;
    }

    count
}

fn print_traces(board: & SquareGrid<Trace>) -> usize {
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

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;
    use common::custom_error::Report;

    #[test]
    fn test_process() -> Result<(), Report> {
        let input = "...#..
......
F...F.
L..7..
......
...#..";
        assert_eq!("290521", process(input)?);
        Ok(())
    }

    #[test]
    fn test_process_tiny() -> Result<(), Report> {
        let input = "F-7
|#|
L-J";
        assert_eq!("50104", process(input)?);
        Ok(())
    }

    #[test]
    fn test_process_large() -> Result<(), Report> {
        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        assert_eq!("1853455", process(input)?);
        Ok(())
    }
}
