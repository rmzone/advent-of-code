use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::Parser;
use nom::character::complete::space1;
use nom::IResult;
use nom::multi::separated_list1;
use nom::sequence::delimited;

pub mod part1;
pub mod part2;

#[derive(Debug, Copy, Clone)]
pub enum Button {
    Number(u32),       // [A]
    Multiply(u32),     // [*A]
    Divide(u32),       // [/A]
    Replace(u32, u32), // [A->B]
    Octal,             // [oct]
    BackSpace,         // [bksp]
}

pub fn parse_input(input: &str) -> IResult<&str, Vec<Button>> {
    separated_list1(space1, delimited(tag("["), button, tag("]"))).parse(input)
}

fn button(input: &str) -> IResult<&str, Button> {
    alt((
        (nom::character::complete::u32, tag("->"), nom::character::complete::u32).map(|(a, _, b)| Button::Replace(a, b)),
        (nom::character::complete::u32).map(Button::Number),
        (tag("*"), nom::character::complete::u32).map(|(_, n)| Button::Multiply(n)),
        (tag("/"), nom::character::complete::u32).map(|(_, n)| Button::Divide(n)),
        (tag("*"), nom::character::complete::u32).map(|(_, n)| Button::Multiply(n)),
        tag("oct").map(|_| Button::Octal),
        tag("bksp").map(|_| Button::BackSpace),
        ))
        .parse(input)
}
