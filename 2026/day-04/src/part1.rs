use common::custom_error::Result;
use tracing::info;
use crate::parse_input;

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let barcodes = parse_input(input);
    info!("{:?}", &barcodes);

    let mut instructions = 0;

    for &bc in barcodes.iter() {
        instructions += calculate_instructions(&bc);
    }

    Ok(instructions.to_string())
}

fn calculate_instructions(bar_code: &str) -> i32 {
    /*
        - look for repeating pattern
        - replace ? to make the smallest repeating pattern
        - this will be recursive
        - use memorization
        - cost is the length of the repeating pattern, extras at the end are discarded.
        - for part 1 the order we choose may not be important?
        - could use iterator like in day-02?
    */

    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;
    use common::custom_error::Report;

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
}
