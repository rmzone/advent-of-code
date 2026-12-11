use common::custom_error::{Report, Result};
use day_04::part2::process;

fn main() -> Result<(), Report> {
    let now = std::time::Instant::now();
    let file = include_str!("../../input.txt");
    let result = process(file)?;
    println!("answer: `{}`, time: {:?}", result, now.elapsed());
    Ok(())
}

// answer: `1872`, time: 68.9621ms
