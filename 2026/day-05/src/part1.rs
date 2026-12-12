use crate::{Button, parse_input, push_button};
use common::custom_error::Result;
use std::collections::{HashSet, VecDeque};
use tracing::info;

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let (_, buttons) = parse_input(input.trim())?;
    info!("buttons: {:?}", buttons);

    // build combos
    let mut combos = vec![vec![]];
    let mut queue = VecDeque::new();

    let start_buttons = buttons
        .iter()
        .filter(|&button| matches!(button, Button::Number(_) | Button::Replace(_, _)))
        .collect::<Vec<_>>();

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
        let mut display = 0;
        for button in combo.iter() {
            display = push_button(display, button).unwrap();
        }

        values.insert(display);
    }

    info!("display: {:?}", values);
    let total = values.into_iter().sum::<u32>();
    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::custom_error::Report;
    use test_log::test;

    #[test]
    fn test_process() -> Result<(), Report> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!("4268", process(input)?);
        Ok(())
    }
}
