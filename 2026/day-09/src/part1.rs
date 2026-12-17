use std::collections::VecDeque;
use common::custom_error::Result;
use tracing::info;
use common::square_grid::SquareGrid;
use crate::{parse_input, Trace, print_traces, fix_traces};

/*
when something exists in an adjacent slot, what can be used:
should have up to 2 matches (ie: we can only connect to two adjacent traces)
left:  '-', 'F', 'L'
right: '-', '7', 'J'
up:    '|', 'F', '7'
down:  '|', 'J', 'L'

empty corners can only be filled as follows:
F.7
...
L.J

rules:
empty corner -> valid corner

2 matches:
left, right  -> '-'
up, down     -> '|'
left, down   -> '7'
right, down  -> 'F'
left, up     -> 'J'
right, up    -> 'L'

2 matches but include a damaged as a possible connection:
left, right  -> '-'
up, down     -> '|'
left, down   -> '7'
right, down  -> 'F'
left, up     -> 'J'
right, up    -> 'L'
*/

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<String> {
    let mut board = parse_input(input.trim());

    // step 1: fix broken traces
    fix_traces(&mut board);

    // step 2: calculate time to print
    let time = print_traces(&board);

    info!("\n{}", board);

    Ok(time.to_string())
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
