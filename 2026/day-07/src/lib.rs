use std::collections::BTreeMap;
use nom::Parser;
use glam::IVec2;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete;
use nom::character::complete::{alpha1, line_ending, space1};
use nom::IResult;
use nom::multi::separated_list1;
use nom::sequence::{separated_pair, terminated};
use crate::Location::{IsAt, IsBetween, IsFrom};

pub mod part1;
pub mod part2;

#[derive(Debug, PartialEq)]
pub struct Instruction<'a> {
    pub id: &'a str,
    pub location: Location<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Location<'a> {
    IsFrom(IVec2, &'a str),
    IsBetween(&'a str, &'a str),
    IsAt(IVec2),
}

pub fn resolve_location<'a>(
    id: &'a str,
    instructions: &BTreeMap<&str, Instruction<'a>>,
    last: Option<(&'a str, &Instruction)>,
) -> IVec2 {
    let &ins = &instructions.get(id).unwrap_or_else(|| panic!("unknown instruction {}", id));
    let last = Some((id, ins));
    match ins.location {
        IsFrom(location, from) => {
            location + resolve_location(from, instructions, last)
        }
        IsBetween(a, b) => {
            let a_location = resolve_location(a, instructions, last);
            let b_location = resolve_location(b, instructions, last);
            a_location + (b_location - a_location) / 2
        }
        IsAt(location) => {
            location
        }
    }
}

pub fn parse_input(input: &str) -> IResult<&str, BTreeMap<&str, Instruction<'_>>> {
    let (input, instructions) = separated_list1(line_ending, instruction).parse(input)?;
    let tree = instructions.into_iter().collect();

    Ok((input, tree))
}

fn instruction(input: &str) -> IResult<&str, (&str, Instruction<'_>)> {
    let (input, id) = terminated(alpha1, space1).parse(input)?;
    let (input, ins) = alt((
        (tag("is between "), alpha1, tag(" and "), alpha1).map(|(_, a, _, b)| Instruction { id, location: IsBetween(a, b) }),
        (tag("is at "), coord).map(|(_, a)| Instruction { id, location: IsAt(a) }),
        (tag("is "), coord, tag(" from "), alpha1).map(|(_, a, _, b)| Instruction { id, location: IsFrom(a, b) }),
        )).parse(input)?;

    Ok((input, (id, ins)))
}

fn coord(input: &str) -> IResult<&str, IVec2> {
    let (input, (x, y)) = separated_pair(complete::i32, tag(","), complete::i32).parse(input)?;
    Ok((input, IVec2::new(x, y)))
}
