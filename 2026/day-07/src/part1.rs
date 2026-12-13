use std::collections::HashMap;
use glam::IVec2;
use common::custom_error::Result;
use tracing::info;
use crate::{parse_input, resolve_location, Instruction, Location};

pub fn process(input: &str) -> Result<String> {
    let (_, instructions) = parse_input(input)?;
    info!("{:?}", instructions);
    let location = resolve_location("SHOVEL", &instructions, None);
    Ok(format!("{},{}", location.x, location.y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;
    use common::custom_error::Report;

    #[test]
    fn test_process() -> Result<(), Report> {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!("10185,13797", process(input)?);
        Ok(())
    }
}
