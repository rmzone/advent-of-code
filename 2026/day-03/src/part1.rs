use std::collections::HashSet;
use glam::IVec2;
use common::{custom_error::Result, parsing::Span};
use tracing::info;

use crate::parse_input;

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let (_, trees) = parse_input(Span::new(input))?;
    let width = trees.iter().map(|t| t.x).max().unwrap() as usize + 1;
    let height = trees.iter().map(|t| t.y).max().unwrap() as usize + 1;

    info!("{}, {}, {:?} ", &width, &height, &trees);

    let mut count = 0;

    for tree in &trees {
        count += count_squares(*tree, &trees, width, height);
    }

    Ok(count.to_string())
}

fn count_squares(tree: IVec2, trees: &HashSet<IVec2>, width: usize, height: usize) -> usize {
    // loop over possible trees in a specific position
    let mut offset = 1;
    let mut count = 0;
    let max_offset =  width + height;

    loop {
        let p1 = IVec2::new(tree.x + offset, tree.y);
        let p2 = IVec2::new(tree.x, tree.y + offset);
        let p3 = IVec2::new(tree.x + offset, tree.y + offset);

        if trees.contains(&p1) && trees.contains(&p2) && trees.contains(&p3) {
            count += 1;
        }

        if offset >= max_offset as i32 {
            break;
        }

        offset += 1;
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;
    use common::custom_error::Report;

    #[test]
    fn test_process() -> Result<(), Report> {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!("5", process(input)?);
        Ok(())
    }
}
