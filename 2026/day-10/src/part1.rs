use glam::IVec2;
use pathfinding::prelude::dijkstra;
use common::custom_error::Result;
use tracing::info;
use common::parsing::Span;
use crate::{parse_input, Map, Tile, DIRECTIONS};

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<String> {
    let (_, maps) = parse_input(Span::new(input.trim()))?;
    let mut result = 1;

    for (index, map) in maps.iter().enumerate() {
        info!("map{}: {}x{} , len:{}",  index, map.width, map.height - map.y_org, map.data.len());
        let map_total = calculate_instructions(map);
        info!("map_total: {}", map_total);
        result *= map_total;
    }

    Ok(result.to_string())
}
fn calculate_instructions(map: &Map) -> u64 {
    let robots = map.data.iter().filter(|&(_, t)| t == &Tile::Robot).map(|(v, _)| v).collect::<Vec<&IVec2>>();
    let shelters = map.data.iter().filter(|&(_, t)| t == &Tile::Shelter).map(|(v, _)| v).collect::<Vec<&IVec2>>();
    info!("robots: {}, shelters: {}", robots.len(), shelters.len());

    let mut total = 0;
    for robot in robots {
        let mut robot_max = u64::MAX;
        for shelter in shelters.iter() {
            let length = map_path(&robot, &shelter, &map);
            if length < robot_max {
                robot_max = length;
            }
        }
        info!("robot max: {}", robot_max);
        total += robot_max;
    }

    total
}

fn map_path(robot: &IVec2, shelter: &IVec2, map: &Map) -> u64 {
    let result: (Vec<IVec2>, u64) = dijkstra(
        robot,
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
        |win| {
            win == shelter
        },
    ).unwrap_or((vec![], u64::MAX));

    result.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;
    use common::custom_error::Report;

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
