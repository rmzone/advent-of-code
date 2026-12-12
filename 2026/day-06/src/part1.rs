use common::custom_error::Result;
use tracing::info;

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {

    // part1 770?
    // part2 4553?
    /*
    build a connected graph from the input
    figure out the center?
    https://en.wikipedia.org/wiki/Graph_center
    https://en.wikipedia.org/wiki/Floyd%E2%80%93Warshall_algorithm

    4--9--2
    |  |  |
    1--6--5
    |  |  |
    3--8--7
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
