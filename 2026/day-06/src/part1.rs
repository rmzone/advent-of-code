use common::custom_error::Result;
use crate::{generate_graph, parse_input};

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    // use dotviz
    let (_, nodes) = parse_input(input.trim())?;
     generate_graph(nodes);
    // 41 * 41
    // center @ 1676


    // for part 2 need to convert to a co-ordinate system
    // r: (47,30)
    // g: (29,59)
    // b: (56,35)
    // 2026: 38,52

    // find rotation / flipping algorithm
    // r: (11,20)
    // g: (10,22)
    // b: (12, 20)
    // 7  -> (12,22)

    /*
    build a connected graph from the input
    figure out the center?
    https://en.wikipedia.org/wiki/Graph_center
    https://en.wikipedia.org/wiki/Floyd%E2%80%93Warshall_algorithm

    // notes: make use of manhatan distance
    // assume we can make a square
    // corners have 2 nodes
    // outside edges have 3 nodes
    // inner have 4

    4--9--2
    |  |  |
    1--6--5
    |  |  |
    3--8--7

    convert each node into a co-ordinate using a neato algoritm. basically put onto a grid

    */
    Ok("day-06 - part 1".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;
    use common::custom_error::Report;

    #[test]
    fn test_process() -> Result<(), Report> {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!("6", process(input)?);
        Ok(())
    }
}
