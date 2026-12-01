use common::custom_error::{Result, Report};
use day_01::part2::process;

fn main() -> Result<(), Report> {
    let now = std::time::Instant::now();
    let file = include_str!("../../input.txt");
    let result = process(file)?;
    println!("answer: `{}`, time: {:?}", result, now.elapsed());
    Ok(())
}

// answer: `100606968`, time: 1.441417ms
