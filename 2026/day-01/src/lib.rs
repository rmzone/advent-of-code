use nom::character::complete::line_ending;
use nom::multi::separated_list1;
use nom::IResult;
use nom::Parser;

pub mod part1;
pub mod part2;

pub fn parse_input(input: &str) -> IResult<&str, Vec<u32>> {
    separated_list1(line_ending, nom::character::complete::u32).parse(input)
}
