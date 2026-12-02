pub mod part1;
pub mod part2;

pub const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub struct WaypointGenerator {
    current: u32,
}

impl WaypointGenerator {
    fn new(start: char) -> Self {
        let current = PATTERN.iter().position(|&c| c == start).unwrap() as u32;
        WaypointGenerator { current }
    }

    fn prev(&mut self) -> Option<char> {
        if self.current == 0 {
            self.current = 5;
        } else {
            self.current -= 1;
        }

        Some(PATTERN[self.current as usize])
    }
}

impl Default for WaypointGenerator {
    fn default() -> Self {
        WaypointGenerator { current: 5 }
    }
}

impl Iterator for WaypointGenerator {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        self.current += 1;
        self.current %= 6;

        Some(PATTERN[self.current as usize])
    }
}
