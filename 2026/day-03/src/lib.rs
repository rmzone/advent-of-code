use std::collections::HashSet;

use common::parsing::{Span, token};
use glam::IVec2;
use nom::{
    IResult, Parser,
    character::complete::line_ending,
    multi::{many1, separated_list1},
};

pub mod part1;
pub mod part2;

pub fn parse_input(input: Span) -> IResult<Span, HashSet<IVec2>> {
    let (input, trees) = separated_list1(line_ending, many1(token("#."))).parse(input)?;

    let trees = trees
        .into_iter()
        .flatten()
        .filter_map(|(pos, value)| (value == '#').then_some(pos))
        .collect::<HashSet<IVec2>>();

    Ok((input, trees))
}
