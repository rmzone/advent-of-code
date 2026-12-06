use std::collections::HashSet;
use glam::IVec2;
use common::custom_error::Result;
use tracing::info;
use common::parsing::Span;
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
    let mut radius = 1;
    let mut count = 0;
    let max_offset =  width + height;

    loop {
        let mut p0 = tree;
        let mut p1 = IVec2::new(tree.x + radius, tree.y);
        let mut p2 = IVec2::new(tree.x, tree.y + radius);
        let mut p3 = IVec2::new(tree.x + radius, tree.y + radius);

        for _ in 0..radius { // might need a while loop
            if trees.contains(&p1) && trees.contains(&p2) && trees.contains(&p3) {
                count += 1;
            }

            rotate_points(&mut p0, &mut p1, &mut p2, &mut p3, radius);
        }

        if radius >= max_offset as i32 {
            break;
        }

        radius += 1;
    }

    count
}

fn rotate_points(p0: &mut IVec2, p1: &mut IVec2, p2: &mut IVec2, p3: &mut IVec2, size: i32) {
    // rotate a set of points based on a matrix of size
    // will always just be the outer ring

    todo!()
}

fn rotate_point(point: &mut IVec2,, size: i32) {
    // rotate a set of points based on a matrix of size
    // will always just be the outer ring

    // which side it the point on?
    // top: y == 0
    // left: x == 0
    // right:...
    // could be a corner

    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;
    use common::custom_error::Report;

    #[test]
    fn test_case0() -> Result<(), Report> {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!("1", process(input)?);
        Ok(())
    }

    #[test]
    fn test_case1() -> Result<(), Report> {
        let input = ".#...
....#
.....
#....
...#.";
        assert_eq!("1", process(input)?);
        Ok(())
    }

    #[test]
    fn test_case2() -> Result<(), Report> {
        let input = "..#..
.....
#...#
.....
..#..";
        assert_eq!("1", process(input)?);
        Ok(())
    }

    #[test]
    fn test_case3() -> Result<(), Report> {
        let input = "....#..
.......
#......
.......
......#
.......
..#....";
        assert_eq!("1", process(input)?);
        Ok(())
    }

    #[test]
    fn test_case4() -> Result<(), Report> {
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!("6", process(input)?);
        Ok(())
    }

    #[test]
    fn test_case5() -> Result<(), Report> {
        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!("5", process(input)?);
        Ok(())
    }

    #[test]
    fn test_case6() -> Result<(), Report> {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!("5", process(input)?);
        Ok(())
    }

    #[test]
    fn test_case7() -> Result<(), Report> {
        let input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!("196", process(input)?);
        Ok(())
    }
}
