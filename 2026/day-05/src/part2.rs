use crate::{parse_input, push_button};
use common::custom_error::Result;
use std::collections::{HashSet, VecDeque};
use tracing::info;

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let (_, buttons) = parse_input(input.trim())?;
    info!("buttons: {:?}", buttons);

    let mut queue: VecDeque<u32> = VecDeque::from([0]);

    let mut values = HashSet::new();

    while let Some(display) = queue.pop_front() {
        for button in buttons.iter() {
            let dsp = push_button(display, button);
            if let Some(dsp) = dsp {
                if values.contains(&dsp) {
                    continue;
                }
                values.insert(dsp);
                queue.push_back(dsp);
            } else {
                continue;
            }
        }
    }

    info!("values count: {:?}", values.len());
    let total = values.into_iter().map(|u| u as u64).sum::<u64>();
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
        assert_eq!("35332647", process(input)?);
        Ok(())
    }
}
