use crate::parse_input;
use common::custom_error::Result;
use tracing::info;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<String> {
    let (_, mut generator) = parse_input(input.trim())?;

    info!("{:?}", generator);

    let password = generator.get_password_with_offest(100000000000000);

    Ok(password)
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::custom_error::Report;
    use test_log::test;

    #[test]
    fn test_process() -> Result<(), Report> {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!("edebcaac", process(input)?);
        Ok(())
    }
}
