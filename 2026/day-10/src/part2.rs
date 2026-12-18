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
        dbg!(
            "map{}: {}x{} , len:{}",
            index,
            map.width,
            map.height - map.y_org,
            map.data.len()
        );
        let map_total = calculate_instructions(map);
        dbg!("map_total: {}", map_total);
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

    let result = dijkstra(
        &robots,
        |positions| {
            DIRECTIONS
                .into_iter()
                .filter_map(|direction| {
                    let mut moved = 0;
                    let next_positions = positions
                        .iter()
                        .map(|current_position| {
                            let next_position = current_position + direction;
                            match map.data.get(&next_position).unwrap() {
                                Tile::Chrystal => *current_position,
                                Tile::Robot => {
                                    moved += 1;
                                    next_position
                                }
                                Tile::Shelter => {
                                    moved += 1;
                                    next_position
                                }
                                Tile::Path => {
                                    moved += 1;
                                    next_position
                                }
                            }
                        })
                        .collect::<Vec<IVec2>>();
                    if moved == 0 {
                        None
                    } else {
                        Some((next_positions, 1))
                    }
                })
                .collect::<Vec<_>>()
        },
        |ends| ends.iter().all(|end| shelters.contains(end)),
    )
    .unwrap();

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
        assert_eq!("11424", process(input)?); // 21 * 16 * 34
        Ok(())
    }
}
