use crate::WaypointGenerator;
use common::custom_error::Result;
use tracing::info;

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let mut program = input.trim().chars().collect::<Vec<char>>();
    let mut optimized_program: Vec<char> = Vec::new();
    let mut waypoint = WaypointGenerator::default();
    let mut current = waypoint.next().unwrap(); // setup and get to the start
    let mut distance = 0;

    while let Some(cmd) = get_next_cmd(current, &mut program, &mut optimized_program) {
        // case when we start on the correct command, we want to go to the next one
        if current == cmd {
            current = waypoint.next().unwrap();
            distance += 1;
        }

        // general case
        while current != cmd {
            current = waypoint.next().unwrap();
            distance += 1;
        }

        info!("{} : {}", &cmd, &distance);
    }

    info!(
        "Optimized: {}",
        optimized_program.iter().collect::<String>()
    );

    Ok(distance.to_string())
}

fn get_next_cmd(
    current: char,
    program: &mut Vec<char>,
    optimized_program: &mut Vec<char>,
) -> Option<char> {
    if !program.is_empty() {
        let mut waypoint = WaypointGenerator::new(current);
        let mut current = current;
        let index: usize;

        loop {
            if let Some(i) = program.iter().position(|&c| c == current) {
                index = i;
                break;
            }

            current = waypoint.prev().unwrap();
        }

        let next = program.remove(index);
        optimized_program.push(next);
        Some(next)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::custom_error::Report;
    use rstest::rstest;

    #[rstest]
    #[case("rybryb", "32")]
    #[case("vrvbvg", "33")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    fn test_process(#[case] input: &str, #[case] expected: &str) -> Result<(), Report> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
