use std::collections::VecDeque;
use std::ops::Index;
use std::panic::Location;
use glam::IVec2;
use common::custom_error::Result;
use tracing::info;
use common::square_grid::SquareGrid;
use crate::{parse_input, Trace, print_traces, fix_traces};

/*
Starting from a semi filled in traces from part 1

F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ

You can repair the rest of the damaged traces to make a single closed loop like this:

F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ

strategy:
start from top left
and follow until we hit the start
if we hit a damaged trace need to recurse choices?

*/

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<String> {
    let mut board = parse_input(input.trim());

    // step 1: fix broken traces
    fix_traces(&mut board);

    // step 2: make trace loop
    loop_traces(&mut board);

    // step 3: calculate time to print
    let time = print_traces(&board);

    info!("\n{}", board);

    Ok(time.to_string())
}

fn loop_traces(board: &mut SquareGrid<Trace>) {
    let start = IVec2::ZERO;
    let mut direction  = IVec2::X;
    let mut position = start + direction;

    while position != start {

        let current = board.get(position);

        // temp code to not recurse
        if direction == IVec2::ZERO {
            info!("ABORT: {}", position);
            break;
        }

        if current == Trace::Damaged {
            direction = next_trace(position, direction, board);
            position += direction;
        } else {
            direction = follow_trace(current, direction);
            position += direction;
        }
    }
}

/*
choose a direction
assume this can be simple?
case 0: going down
three possible squares
1, 2, or 3 damaged.

try if any not damaged and is valid go in that direction.

*/

fn next_trace(location: IVec2, direction: IVec2, board: &mut SquareGrid<Trace>) -> IVec2 {
    // ignore where we came from
    let last_location = location - direction;
    let position_left = location + IVec2::NEG_X;
    let position_right = location + IVec2::X;
    let position_up = location + IVec2::NEG_Y;
    let position_down = location + IVec2::Y;

    let left = if location.x == 0 || last_location == position_left { Trace::None } else { board.get(position_left) };
    let right = if last_location == position_right { Trace::None } else { board.get(position_right) };
    let up = if location.y == 0 || last_location == position_up { Trace::None } else { board.get(position_up) };
    let down = if last_location == position_down { Trace::None } else { board.get(position_down) };

    // determine what connections are available
    let can_use_left = left != Trace::None && matches!(left, Trace::Horizontal | Trace::BelowRight | Trace::AboveRight);
    let can_use_right = right != Trace::None && matches!(right, Trace::Horizontal | Trace::BelowLeft | Trace::AboveLeft);
    let can_use_up = up != Trace::None && matches!(up, Trace::Vertical | Trace::BelowRight | Trace::BelowLeft);
    let can_use_down = down != Trace::None && matches!(down, Trace::Vertical | Trace::AboveRight | Trace::AboveLeft);
    let can_use_count = vec![can_use_left, can_use_right, can_use_up, can_use_down].iter().filter(|&&x| x).count();
    info!("can_use: {:?} l:{}, r:{}, u:{}, d:{}", location, can_use_left, can_use_right, can_use_up, can_use_down);

    // let obstruction_left = left != Trace::None && matches!(left, Trace::Obstruction);
    // let obstruction_right = right != Trace::None && matches!(right, Trace::Obstruction);
    // let obstruction_up = up != Trace::None && matches!(up, Trace::Obstruction);
    // let obstruction_down = down != Trace::None && matches!(down, Trace::Obstruction);
    // let obstruction_count = vec![obstruction_left, obstruction_right, obstruction_up, obstruction_down].iter().filter(|&&x| x).count();
    // info!("obstruction: {:?} l:{}, r:{}, u:{}, d:{}", location, obstruction_left, obstruction_right, obstruction_up, obstruction_down);

    if can_use_count == 1 {
        if can_use_left {
            if direction == IVec2::NEG_X {
                board.set(location, Trace::Horizontal);
            } else if direction == IVec2::Y {
                board.set(location, Trace::AboveLeft);
            } else if direction == IVec2::NEG_Y {
                board.set(location, Trace::BelowLeft);
            } else {
                panic!();
            }
            return IVec2::NEG_X;
        }

        if can_use_right {
            if direction == IVec2::X {
                board.set(location, Trace::Horizontal);
            } else if direction == IVec2::Y {
                board.set(location, Trace::AboveRight);
            } else if direction == IVec2::NEG_Y {
                board.set(location, Trace::BelowRight);
            } else {
                panic!();
            }
            return IVec2::X;
        }

        if can_use_up {
            if direction == IVec2::X {
                board.set(location, Trace::AboveLeft);
            } else if direction == IVec2::NEG_X {
                board.set(location, Trace::AboveRight);
            } else if direction == IVec2::NEG_Y {
                board.set(location, Trace::Vertical);
            } else {
                panic!();
            }
            return IVec2::NEG_Y;
        }

        if can_use_down {
            if direction == IVec2::X {
                board.set(location, Trace::BelowLeft);
            } else if direction == IVec2::NEG_X {
                board.set(location, Trace::BelowRight);
            } else if direction == IVec2::Y {
                board.set(location, Trace::Vertical);
            } else {
                panic!();
            }
            return IVec2::Y;
        }
    }

    let can_slot_left = can_use_left || left == Trace::Damaged;
    let can_slot_right = can_use_right || right == Trace::Damaged;
    let can_slot_up = can_use_up || up == Trace::Damaged;
    let can_slot_down = can_use_down || down == Trace::Damaged;
    let can_slot_count =  vec![can_slot_left, can_slot_right, can_slot_up, can_slot_down].iter().filter(|&&x| x).count();
    info!("can_slot: {:?} l:{}, r:{}, u:{}, d:{}", location, can_slot_left, can_slot_right, can_slot_up, can_slot_down);

    if can_use_count == 0 && can_slot_count == 1 {
        if direction == IVec2::X {
            if can_slot_left {
                board.set(location, Trace::Horizontal);
                return direction;
            } else  if can_slot_up {
                board.set(location, Trace::AboveLeft);
                return IVec2::NEG_Y;
            } else  if can_slot_down {
                board.set(location, Trace::BelowLeft);
                return IVec2::Y;
            } else {
                panic!();
            }
        }

        if direction == IVec2::NEG_X {
            if can_slot_right {
                board.set(location, Trace::Horizontal);
                return direction;
            } else  if can_slot_up {
                board.set(location, Trace::AboveRight);
                return IVec2::NEG_Y;
            } else  if can_slot_down {
                board.set(location, Trace::BelowRight);
                return IVec2::Y;
            } else {
                panic!();
            }
        }

        if direction == IVec2::Y {
            if can_slot_down {
                board.set(location, Trace::Vertical);
                return direction;
            } else  if can_slot_left {
                board.set(location, Trace::AboveLeft);
                return IVec2::NEG_X;
            } else  if can_slot_right {
                board.set(location, Trace::AboveRight);
                return IVec2::X;
            } else {
                panic!();
            }
        }

        if direction == IVec2::NEG_Y {
            if can_slot_up {
                board.set(location, Trace::Vertical);
                return direction;
            } else  if can_slot_left {
                board.set(location, Trace::BelowLeft);
                return IVec2::NEG_X;
            } else  if can_slot_right {
                board.set(location, Trace::BelowRight);
                return IVec2::X;
            } else {
                panic!();
            }
        }
    }

    // will abort if we hit here
    // hit the case of multiple choices!!!
    IVec2::ZERO
}

fn follow_trace(trace: Trace, direction: IVec2) -> IVec2 {
    let mut new_direction = direction;
    // assume we have no errors and are always pointing in a valid direction
    // then only specific cases we need to turn 90deg
    match trace {
        Trace::None | Trace::Damaged | Trace::Obstruction => {
            panic!("{}: unexpected direction: {:?}", trace, direction);
        },
        Trace::Vertical => {
            if direction != IVec2::Y && direction != IVec2::NEG_Y {
                panic!("{}: unexpected direction: {:?}", trace, direction);
            }
        }
        Trace::Horizontal => {
            if direction != IVec2::X && direction != IVec2::NEG_X {
                panic!("{}: unexpected direction: {:?}", trace, direction);
            }
        }
        Trace::BelowRight => {
            if direction == IVec2::NEG_X {
                new_direction = IVec2::Y;
            } else if direction == IVec2::NEG_Y {
                new_direction = IVec2::X;
            } else {
                panic!("{}: unexpected direction: {:?}", trace, direction);
            }
        }
        Trace::BelowLeft => {
            if direction == IVec2::X {
                new_direction = IVec2::Y;
            } else if direction == IVec2::NEG_Y {
                new_direction = IVec2::NEG_X;
            } else {
                panic!("{}: unexpected direction: {:?}", trace, direction);
            }
        }
        Trace::AboveRight => {
            if direction == IVec2::Y {
                new_direction = IVec2::X;
            } else if direction == IVec2::NEG_X {
                new_direction = IVec2::NEG_Y;
            } else {
                panic!("{}: unexpected direction: {:?}", trace, direction);
            }
        }
        Trace::AboveLeft => {
            if direction == IVec2::Y {
                new_direction = IVec2::NEG_X;
            } else if direction == IVec2::X {
                new_direction = IVec2::NEG_Y;
            } else {
                panic!("{}: unexpected direction: {:?}", trace, direction);
            }
        }
    }

    new_direction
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
        assert_eq!("662985", process(input)?);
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
        assert_eq!("2663193", process(input)?);
        Ok(())
    }
}
