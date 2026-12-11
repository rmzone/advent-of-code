use crate::{is_valid, parse_input};
use common::custom_error::Result;
use std::collections::{HashSet, VecDeque};
use tracing::info;

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let barcodes = parse_input(input);
    info!("{:?}", &barcodes);

    let mut instructions = 0;
    let mut queue: VecDeque<String> = VecDeque::new();

    for &bc in barcodes.iter() {
        info!("Calculating: {:?}", bc);
        queue.clear();
        if let Some(count) = calculate_instructions("".to_string(), bc, &mut queue) {
            info!("Count: {}", count);
            instructions += count;
        }
    }

    Ok(instructions.to_string())
}

fn calculate_instructions(
    ins: String,
    bar_code: &str,
    queue: &mut VecDeque<String>,
) -> Option<usize> {
    if !ins.is_empty() && is_valid(bar_code, &ins) {
        return Some(ins.len());
    }

    if ins.len() == bar_code.len() {
        panic!("No possible solutions found for '{}'", bar_code);
    }

    // add the next char to the queue. if a wildcard and one entry for each unique char in the
    let mut unique_chars = bar_code
        .chars()
        .filter(|&c| c != '?')
        .collect::<HashSet<char>>();
    if unique_chars.is_empty() {
        // special case all wildcards in the input
        unique_chars.insert('r');
    }

    let next = bar_code.chars().nth(ins.len()).unwrap();
    if next == '?' {
        for ch in unique_chars {
            queue.push_back(format!("{}{}", ins, ch));
        }
    } else {
        queue.push_back(format!("{}{}", ins, next));
    }

    while let Some(item) = queue.pop_front() {
        info!("De-Queue: {}", &item);
        if let Some(count) = calculate_instructions(item, bar_code, queue) {
            return Some(count);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::custom_error::Report;
    use test_log::test;

    #[test]
    fn test_process() -> Result<(), Report> {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!("16", process(input)?);
        Ok(())
    }

    #[test]
    fn test_process_all_wildcards() -> Result<(), Report> {
        let input = "???";
        assert_eq!("1", process(input)?);
        Ok(())
    }

    #[test]
    fn test_process_single() -> Result<(), Report> {
        let input = "???";
        assert_eq!("1", process(input)?);
        Ok(())
    }

    #[test]
    fn test_is_valid() {
        let result = is_valid("???", &"r".to_string());
        assert_eq!(result, true);
    }
}
