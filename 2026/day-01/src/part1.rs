use crate::parse_input;
use common::custom_error::Result;
use std::collections::HashMap;
use tracing::info;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<String> {
    let (_, ids) = parse_input(input)?;

    let mut result = ids
        .iter()
        .fold(HashMap::new(), |mut counts, &x| {
            counts.entry(x).and_modify(|v| *v += 1).or_insert(1);
            counts
        })
        .into_iter()
        .map(|(k, v)| (v, k))
        .collect::<Vec<(u32, u32)>>();

    result.sort_by_key(|a| std::cmp::Reverse(a.0));
    let result: u32 = result.into_iter().map(|(_, k)| k).take(3).product();

    info!("Result: {}", result);

    // sort by value output keys;

    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::custom_error::Report;
    use test_log::test;

    #[test]
    fn test_process() -> Result<(), Report> {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!("186276", process(input)?);
        Ok(())
    }
}
