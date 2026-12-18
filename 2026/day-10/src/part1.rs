use crate::{DIRECTIONS, Map, Tile, parse_input};
use common::custom_error::Result;
use common::parsing::Span;
use glam::IVec2;
use pathfinding::prelude::dijkstra;
use tracing::info;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<String> {
    let (_, maps) = parse_input(Span::new(input.trim()))?;
    let mut result = 1;

    for (index, map) in maps.iter().enumerate() {
        info!(
            "map{}: {}x{} , len:{}",
            index,
            map.width,
            map.height - map.y_org,
            map.data.len()
        );
        let map_total = calculate_instructions(map);
        info!("map_total: {}", map_total);
        result *= map_total;
    }

    Ok(result.to_string())
}
fn calculate_instructions(map: &Map) -> u64 {
    let robots = map
        .data
        .iter()
        .filter(|&(_, t)| t == &Tile::Robot)
        .map(|(v, _)| v)
        .cloned()
        .collect::<Vec<IVec2>>();
    let shelters = map
        .data
        .iter()
        .filter(|&(_, t)| t == &Tile::Shelter)
        .map(|(v, _)| v)
        .cloned()
        .collect::<Vec<IVec2>>();
    info!("robots: {}, shelters: {}", robots.len(), shelters.len());

    robots
        .into_iter()
        .map(|robot| map_path(robot, &shelters, map))
        .sum::<u64>()
}

fn map_path(robot: IVec2, shelters: &[IVec2], map: &Map) -> u64 {
    let result: (Vec<IVec2>, u64) = dijkstra(
        &robot,
        |position| {
            DIRECTIONS
                .into_iter()
                .filter_map(|direction| {
                    let next_position = direction + *position;
                    let next = map.data.get(&next_position).unwrap();
                    if next == &Tile::Chrystal {
                        return None;
                    }
                    Some((next_position, 1))
                })
                .collect::<Vec<_>>()
        },
        |end| shelters.contains(end),
    )
    .unwrap_or((vec![], u64::MAX));

    result.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::custom_error::Report;
    use test_log::test;

    #[test]
    fn test_process() -> Result<(), Report> {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        assert_eq!("48384", process(input)?);
        Ok(())
    }
}
