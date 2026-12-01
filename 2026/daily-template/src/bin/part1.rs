use common::custom_error::{Result, Report};
use {{crate_name}}::part1::process;

fn main() -> Result<(), Report> {
    let now = std::time::Instant::now();
    let file = include_str!("../../input.txt");
    let result = process(file)?;
    println!("answer: `{}`, time: {:?}", result, now.elapsed());
    Ok(())
}
