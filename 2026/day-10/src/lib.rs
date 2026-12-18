use common::parsing::{Span, token};
use glam::IVec2;
use nom::character::complete::line_ending;
use nom::multi::{many1, separated_list1};
use nom::{IResult, Parser};
use std::collections::HashMap;

pub mod part1;
pub mod part2;

pub const DIRECTIONS: [IVec2; 4] = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];

#[derive(Debug, PartialEq)]
pub enum Tile {
    Chrystal,
    Robot,
    Shelter,
    Path,
}

#[derive(Debug)]
pub struct Map {
    pub width: usize,
    pub height: usize,
    pub y_org: usize,
    pub data: HashMap<IVec2, Tile>,
}

impl Map {
    pub fn new(data: HashMap<IVec2, Tile>) -> Self {
        let width: usize = (data.keys().map(|v| v.x).max().unwrap_or(0) + 1) as usize;
        let height = (data.keys().map(|v| v.y).max().unwrap_or(0) + 1) as usize;
        let y_org = data.keys().map(|v| v.y).min().unwrap_or(0) as usize;
        Map {
            data,
            width,
            height,
            y_org,
        }
    }
}

pub fn parse_input(input: Span) -> IResult<Span, Vec<Map>> {
    separated_list1((line_ending, line_ending), parse_map).parse(input)
}

fn parse_map(input: Span) -> IResult<Span, Map> {
    let (input, raw) = separated_list1(line_ending, many1(token("#@S."))).parse(input)?;
    let map = raw
        .into_iter()
        .flat_map(|v| {
            v.into_iter().map(|(v, c)| {
                (
                    v,
                    match c {
                        '#' => Tile::Chrystal,
                        '@' => Tile::Robot,
                        'S' => Tile::Shelter,
                        '.' => Tile::Path,
                        _ => unreachable!(),
                    },
                )
            })
        })
        .collect::<HashMap<IVec2, Tile>>();

    Ok((input, Map::new(map)))
}
