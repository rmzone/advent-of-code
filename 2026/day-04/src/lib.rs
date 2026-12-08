pub mod part1;
pub mod part2;

pub const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn parse_input(input: &str) -> Vec<&str> {
    input.lines().collect()
}
