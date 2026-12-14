use common::custom_error::{Report, Result};
use day_08::part1::process;

fn main() -> Result<(), Report> {
    let now = std::time::Instant::now();
    let file = include_str!("../../input.txt");
    let result = process(file)?;
    println!("answer: `{}`, time: {:?}", result, now.elapsed());
    Ok(())
}

// answer: `mfbscpmknbskmfbs`, time: 213.2µs
