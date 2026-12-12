use nom::IResult;
use nom::Parser;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::space1;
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
        (
            nom::character::complete::u32,
            tag("->"),
            nom::character::complete::u32,
        )
            .map(|(a, _, b)| Button::Replace(a, b)),
        (nom::character::complete::u32).map(Button::Number),
        (tag("*"), nom::character::complete::u32).map(|(_, n)| Button::Multiply(n)),
        (tag("/"), nom::character::complete::u32).map(|(_, n)| Button::Divide(n)),
        (tag("*"), nom::character::complete::u32).map(|(_, n)| Button::Multiply(n)),
        tag("oct").map(|_| Button::Octal),
        tag("bksp").map(|_| Button::BackSpace),
    ))
    .parse(input)
}

pub fn push_button(display: u32, button: &Button) -> Option<u32> {
    let mut display = display;
    match button {
        Button::Number(n) => {
            if display == 0 {
                display = *n;
            } else {
                display = display * 10 + n;
            }
        }
        Button::Multiply(n) => {
            display *= n;
        }
        Button::Divide(n) => {
            display /= n;
        }
        Button::Replace(a, b) => {
            let a = a.to_string();
            let b = b.to_string();
            let screen = display.to_string();
            let result = screen.replace(&a, &b);
            display = result.parse::<u32>().unwrap();
        }
        Button::Octal => {
            let text = format!("{:o}", display);
            display = text.parse::<u32>().unwrap();
        }
        Button::BackSpace => {
            let screen = display.to_string();
            if screen.len() == 1 {
                display = 0;
            } else {
                display = screen[0..screen.len() - 1].parse::<u32>().unwrap();
            }
        }
    }

    // check if we overflowed the display
    // applies to part 2
    let screen = display.to_string();
    if screen.len() > 4 {
        return None;
    }

    Some(display)
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;

    #[test]
    fn test_pushbutton() {
        let mut display = 0;
        display = push_button(display, &Button::Number(3)).unwrap();
        assert_eq!(3, display);

        let mut display = 0;
        display = push_button(display, &Button::Number(3)).unwrap();
        display = push_button(display, &Button::Number(3)).unwrap();
        assert_eq!(33, display);

        let mut display = 0;
        display = push_button(display, &Button::Multiply(11)).unwrap();
        assert_eq!(0, display);

        let mut display = 0;
        display = push_button(display, &Button::Number(123)).unwrap();
        display = push_button(display, &Button::Multiply(11)).unwrap();
        assert_eq!(1353, display);

        let mut display = 0;
        display = push_button(display, &Button::Number(16)).unwrap();
        display = push_button(display, &Button::Divide(7)).unwrap();
        assert_eq!(2, display);

        let mut display = 0;
        display = push_button(display, &Button::Number(118)).unwrap();
        display = push_button(display, &Button::Divide(7)).unwrap();
        assert_eq!(16, display);

        let mut display = 0;
        display = push_button(display, &Button::Number(101)).unwrap();
        display = push_button(display, &Button::Replace(1, 8)).unwrap();
        assert_eq!(808, display);

        let mut display = 0;
        display = push_button(display, &Button::Number(123)).unwrap();
        display = push_button(display, &Button::Octal).unwrap();
        assert_eq!(173, display);

        let mut display = 0;
        display = push_button(display, &Button::Number(26)).unwrap();
        display = push_button(display, &Button::BackSpace).unwrap();
        assert_eq!(2, display);

        let mut display = 0;
        display = push_button(display, &Button::Number(2)).unwrap();
        display = push_button(display, &Button::BackSpace).unwrap();
        assert_eq!(0, display);

        // for part2
        let mut display = 0;
        display = push_button(display, &Button::Number(4096)).unwrap();
        display = push_button(display, &Button::Multiply(2)).unwrap();
        assert_eq!(8192, display);

        let mut display = 0;
        display = push_button(display, &Button::Number(8192)).unwrap();
        let result = push_button(display, &Button::Multiply(2)).is_none();
        assert_eq!(true, result);
    }
}
