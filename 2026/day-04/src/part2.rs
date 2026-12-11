use common::custom_error::Result;

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let barcode = input.lines().collect::<String>();
    let result = calculate_instruction(&barcode);
    Ok(result.to_string())
}

// Recursive pattern from part1 explodes. So I had to find a better way.
// the trick seems to be to replace the current `instruction` with the current `bar_code` when
// the `instruction` is `?`, and skip when the `bar_code` is `?`
fn calculate_instruction(bar_code: &str) -> usize {
    for slice in 1..=bar_code.len() {
        let mut instruction = bar_code[0..slice].chars().collect::<Vec<_>>();
        if check_valid(&mut instruction, bar_code) {
            return slice;
        }
    }

    0
}

fn check_valid(instruction: &mut [char], bar_code: &str) -> bool {
    let mut indices = (0..instruction.len()).into_iter().cycle();

    for ch in bar_code.chars() {
        let current_index = indices.next().unwrap();
        if ch == '?' {
            continue;
        }
        let current = instruction[current_index];
        if current == '?' {
            instruction[current_index] = ch;
            continue;
        }
        if current != ch {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::custom_error::Report;
    use test_log::test;

    #[test]
    fn test_process() -> Result<(), Report> {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!("16", process(input)?);
        Ok(())
    }
}
