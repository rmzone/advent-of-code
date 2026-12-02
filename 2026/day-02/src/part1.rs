use crate::WaypointGenerator;
use common::custom_error::Result;
use tracing::info;

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let program = input.trim().chars().collect::<Vec<char>>();
    let mut waypoint = WaypointGenerator::default();
    let mut current = waypoint.next().unwrap(); // setup and get to the start
    let mut distance = 0;

    for cmd in program {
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

    Ok(distance.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::custom_error::Report;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", "16")]
    #[case("roygbv", "11")]
    #[case("vbgyor", "30")]
    #[case("vvvvvv", "35")]
    fn test_process(#[case] input: &str, #[case] expected: &str) -> Result<(), Report> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
