use common::custom_error::Result;
use tracing::info;

#[tracing::instrument(skip(input))]
pub fn process(_input: &str) -> Result<String> {
    todo!("{{project-name}} - part 2");
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;
    use common::custom_error::Report;

    #[test]
    fn test_process() -> Result<(), Report> {
        todo!("haven't built test yet");
        let input = "";
        assert_eq!("", process(input)?);
        Ok(())
    }
}
