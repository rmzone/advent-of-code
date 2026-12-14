use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, line_ending};
use nom::sequence::terminated;
use nom::{IResult, Parser};
use tracing::info;

pub mod part1;
pub mod part2;

#[derive(Debug)]
pub struct Generator {
    seed: String,
    start: usize,
    length: usize,
}

impl Generator {
    pub fn new(seed: &str, start: i32, length: i32) -> Generator {
        Generator {
            seed: seed.to_string(),
            start: start as usize,
            length: length as usize,
        }
    }

    /// Brute force for part 1
    pub fn get_password(&mut self) -> String {
        let mut n = 0;
        let required_length = self.length + self.start;
        info!("{}: {}", 0, self.seed);

        loop {
            n += 1;
            let temp = &self.seed[n - 1..2 * n - 1]
                .chars()
                .rev()
                .collect::<String>();
            self.seed += &temp.to_string();
            info!("{}: {}", n, self.seed);

            if self.seed.len() >= required_length {
                break;
            }
        }

        self.seed[self.start - 1..self.start - 1 + self.length].to_string()
    }

    /// In order to find the pth character in the password, we need to recursively find where
    /// that character came from, until our position fall in the original seed.
    /// After generating the Nth block of the seed. The jth character came from 2N - j.
    /// To Find N we find the smallest value that satisfies:
    /// N(N+1) >= 2 * (j - seed_len)
    pub fn get_password_with_offest(&mut self, offset: usize) -> String {
        self.start += offset;
        let mut password = String::new();

        info!("seed: {}", self.seed);

        for p in 0..self.length {
            let mut position = self.start + p;
            let mut iterations = 0;

            info!("iterations: {}: {}", iterations, position);

            while position > self.seed.len() {
                let n = self.calculate_n(position);
                let len = self.seed.len() + n * (n + 1) / 2;
                position = len + n - position;

                iterations += 1;
                info!("iterations: {}, {}, {}", iterations, n, position);
            }

            password += &self.seed[position - 1..position];
            info!("partial password: {}", password);
        }

        password
    }

    /// Calculate the min number of steps required (N) in order to generate
    /// a seed of specific length
    fn calculate_n(&self, length: usize) -> usize {
        let d = 2 * (length - self.seed.len());
        let mut n = 1;
        loop {
            if n * (n + 1) >= d {
                break;
            }
            n += 1;
        }

        n
    }
}

pub fn parse_input(input: &str) -> IResult<&str, Generator> {
    let (input, (_, seed)) = terminated((tag("Seed: "), alpha1), line_ending).parse(input)?;
    let (input, (_, start)) = terminated(
        (tag("Password start: "), nom::character::complete::i32),
        line_ending,
    )
    .parse(input)?;
    let (input, (_, length)) =
        (tag("Password length: "), nom::character::complete::i32).parse(input)?;
    Ok((input, Generator::new(seed, start, length)))
}
