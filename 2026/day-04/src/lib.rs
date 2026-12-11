pub mod part1;
pub mod part2;

pub fn parse_input(input: &str) -> Vec<&str> {
    input.lines().collect()
}

pub fn is_valid(bar_code: &str, ins: &str) -> bool {
    let repeat = bar_code.len() / ins.len() + 1;
    let printed = ins.repeat(repeat);
    let printed = &printed[0..bar_code.len()];

    // check
    for (left, right) in bar_code.chars().zip(printed.chars()) {
        if left == '?' {
            continue;
        }

        if left != right {
            return false;
        }
    }

    true
}
