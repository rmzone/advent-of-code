use std::collections::{HashSet, VecDeque};
use common::custom_error::Result;
use tracing::info;
use crate::{parse_input, Button};

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let (_, buttons) = parse_input(input.trim())?;
    info!("buttons: {:?}", buttons);

    // build combos
    let mut combos = vec![vec![]];
    let mut queue = VecDeque::new();

    let start_buttons = buttons.iter().filter(|&button| matches!(
        button, Button::Number(_) | Button::Replace(_, _))).collect::<Vec<_>>();

    for nb in start_buttons.iter() {
        let combo = vec![**nb];
        combos.push(combo.clone());
        queue.push_back(combo);
    }

    for len in 1..3 {
        while let Some(item) = queue.pop_front() {
            if item.len() > len {
                // done the current slice
                queue.push_front(item);
                break;
            }

            for button in buttons.iter() {
                let mut temp = item.clone();
                temp.push(*button);
                combos.push(temp.clone());
                queue.push_back(temp);
            }
        }
    }

    let mut values = HashSet::new();

    info!("combos: {}", combos.len());

    for combo in combos {
        let dsp = push_buttons(&combo);
        info!("combo: {:?} -> {}", &combo, dsp);
        values.insert(dsp);
    }

    info!("display: {:?}", values);
    let total = values.into_iter().sum::<u32>();
    Ok(total.to_string())
}

fn push_buttons(buttons: &[Button]) -> u32 {
    let mut display = 0u32;

    for button in buttons {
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
                let text = display.to_string();
                let result = text.replace(&a, &b);
                display = result.parse::<u32>().unwrap();
            }
            Button::Octal => {
                let text = format!("{:o}", display);
                display = text.parse::<u32>().unwrap();
            }
            Button::BackSpace => {
                let text = display.to_string();
                if text.len() == 1 {
                    display = 0;
                } else {
                    display = text[0..text.len() - 1].parse::<u32>().unwrap();
                }
            }
        }
    }

    display
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;
    use common::custom_error::Report;

    #[test]
    fn test_process() -> Result<(), Report> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!("4268", process(input)?);
        Ok(())
    }

    #[test]
    fn test_pushbuttons() {
        let buttons = vec![];
        assert_eq!(0, push_buttons(&buttons));

        let buttons = vec![Button::Number(3)];
        assert_eq!(3, push_buttons(&buttons));

        let buttons = vec![Button::Number(3), Button::Number(3)];
        assert_eq!(33, push_buttons(&buttons));

        let buttons = vec![Button::Multiply(11)];
        assert_eq!(0, push_buttons(&buttons));

        let buttons = vec![Button::Number(123), Button::Multiply(11)];
        assert_eq!(1353, push_buttons(&buttons));

        let buttons = vec![Button::Number(118), Button::Divide(7)];
        assert_eq!(16, push_buttons(&buttons));

        let buttons = vec![Button::Number(16), Button::Divide(7)];
        assert_eq!(2, push_buttons(&buttons));

        let buttons = vec![Button::Number(101), Button::Replace(1, 8)];
        assert_eq!(808, push_buttons(&buttons));

        let buttons = vec![Button::Number(123), Button::Octal];
        assert_eq!(173, push_buttons(&buttons));

        let buttons = vec![Button::Number(26), Button::BackSpace];
        assert_eq!(2, push_buttons(&buttons));

        let buttons = vec![Button::Number(2), Button::BackSpace];
        assert_eq!(0, push_buttons(&buttons));
    }
}
