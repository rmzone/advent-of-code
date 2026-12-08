use crate::parse_input;
use common::custom_error::Result;
use common::parsing::Span;
use glam::IVec2;
use std::collections::HashSet;
use tracing::info;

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
    let max_offset = width + height;

    loop {
        let mut p0 = IVec2::ZERO;
        let mut p1 = IVec2::new(radius, 0);
        let mut p2 = IVec2::new(0, radius);
        let mut p3 = IVec2::new(radius, radius);

        for _ in 0..radius {
            let offset = IVec2::new(tree.x - p0.x, tree.y - p0.y);
            if trees.contains(&(p1 + offset))
                && trees.contains(&(p2 + offset))
                && trees.contains(&(p3 + offset))
            {
                count += 1;
            }

            if radius > 1 {
                //  info!("loop: {}, {}", i, radius);
                rotate_points(&mut p0, &mut p1, &mut p2, &mut p3, radius);
            }

            // todo: check if any of the points are out range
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
    // p0 is fixed, and we always know it is valid
    // will always just be the outer ring
    // info!("rotate_points: {} {} {} {}", p0, p1, p2, p3);

    let tp0 = rotate_point(*p0, size);
    //let offset = IVec2::new(root.x - p0.x, root.y - p0.y);
    p0.x = tp0.x; // + offset.x;
    p0.y = tp0.y; // + offset.y;

    let tp1 = rotate_point(*p1, size);
    p1.x = tp1.x; // + offset.x;
    p1.y = tp1.y; // + offset.y;

    let tp2 = rotate_point(*p2, size);
    p2.x = tp2.x; // + offset.x;
    p2.y = tp2.y; // + offset.y;

    let tp3 = rotate_point(*p3, size);
    p3.x = tp3.x; // + offset.x;
    p3.y = tp3.y; // + offset.y;
}

fn rotate_point(point: IVec2, size: i32) -> IVec2 {
    // rotate a set of points based on a matrix of size
    // will always just be the outer ring
    // one of 8 spots:
    // corners:
    // case 0: x = 0, y = 0                   => (x+1, y)
    // case 1: x = size-1, y = 0              => (x, y+1)
    // case 2: x = size-1, y = size-1         => (x-1, y)
    // case 3: x = 0, y = size-1              => (0, y-1)
    // edges:
    // case 4: 0 < x < size-1, y = 0          => (x+1, y)
    // case 5: x = size-1, 0 < y < size - 1   => (x, y+1)
    // case 6: 0 < x < size-1, y = size-1     => (x-1, y)
    // case 7: x = 0, 0 < y < size - 1        => (x, y-1)

    // can be reduced to 4 cases:
    // case 0: 0 <= x < size-1, y = 0         => (x+1, y)
    // case 1: x = size-1, 0 <= y < size - 1  => (x, y+1)
    // case 2:  0 < x <= size-1, y = size-1   => (x-1, y)
    // case 3: x = 0, 0 < y <= size - 1       => (0, y-1)

    //  info!("Rotate Start: {}, size: {}", point, size);

    // Origin is 0,0. caller must adjust offset
    let offset: IVec2 = if point.x >= 0 && point.x < size && point.y == 0 {
        IVec2::new(1, 0) // top
    } else if point.x == size && point.y >= 0 && point.y < size {
        IVec2::new(0, 1) // right
    } else if point.x > 0 && point.x <= size && point.y == size {
        IVec2::new(-1, 0) // bottom
    } else if point.x == 0 && point.y >= 0 && point.y <= size {
        IVec2::new(0, -1) // left
    } else {
        unreachable!("{} {}", point, size)
    };

    //  info!("Rotate End: {} -> {}, size: {}", point, point + offset, size);

    point + offset
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::custom_error::Report;
    use test_log::test;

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
        assert_eq!("6", process(input)?);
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
