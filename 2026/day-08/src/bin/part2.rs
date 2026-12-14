use common::custom_error::{Report, Result};
use day_08::part2::process;

fn main() -> Result<(), Report> {
    let now = std::time::Instant::now();
    let file = include_str!("../../input.txt");
    let result = process(file)?;
    println!("answer: `{}`, time: {:?}", result, now.elapsed());
    Ok(())
}

// answer: `kcpmmksbnkcpbfmb`, time: 679.9007ms
