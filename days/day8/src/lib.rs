use std::{num::ParseIntError, str::FromStr};

use derive_more::{Display, Error, From};

#[derive(Debug, Display, Error, From)]
pub enum Error {
    Parse(#[error(ignore)] String),
    ParseInt(ParseIntError),
}

pub struct WordPass {
    seed: String,
    start: usize,
    length: usize,
}

impl FromStr for WordPass {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut seed = String::new();
        let mut start = 0;
        let mut length = 0;

        // We *assume* there is only one line for each field
        for line in s.lines() {
            let mut split = line.split(':');
            let (name, value) = split
                .next()
                .zip(split.next())
                .ok_or_else(|| Error::Parse(line.to_string()))?;

            match name {
                "Seed" => seed.push_str(value.trim()),
                "Password start" => start = value.trim().parse()?,
                "Password length" => length = value.trim().parse()?,
                _ => return Err(Error::Parse(s.to_string())),
            };
        }

        if seed.is_empty() || start == 0 || length == 0 {
            return Err(Error::Parse(s.to_string()));
        }

        Ok(Self {
            seed,
            start,
            length,
        })
    }
}

impl WordPass {
    // Initial solution to pt. 1 - Turns out the offset function is actually faster (Makes
    // sense, because it doesn't allocate a new Vec every loop..).
    pub fn find_password_old(&self) -> String {
        let needed = self.start + self.length;

        let mut buffer = self.seed.clone();
        let mut step = 1;

        while buffer.len() < needed {
            let push = buffer.chars().skip(step - 1).take(step).collect::<Vec<_>>();
            buffer.extend(push.iter().rev());
            step += 1;
        }

        buffer
            .get((self.start - 1)..(needed - 1))
            .unwrap()
            .to_string()
    }

    pub fn find_password(&self, offset: usize) -> String {
        // We know the length of the seed
        // We know that each character is only from the seed
        // We know that the order is reversed upon inserting them
        //
        // Can we somehow calculate what any character would be, at a specific position?
        //
        // Got a couple of hints on reddit, but i'm very happy with my own ability to resolve most of this myself.

        let start = offset + self.start;
        let end = start + self.length;

        let mut buffer = String::new();

        // Cook down each index to be within the seed
        for mut index in start..end {
            while index > self.seed.len() {
                let (step, length) = find_step_of_index(index - self.seed.len());

                // Sub-index (index within the block/step)
                let subindex = (length - step).abs_diff(index - self.seed.len());

                // Flip subindex relative to the step length (reverse the "block")
                let flipped_subindex = step - subindex;

                // Then next index is step + subindex (Subindex can be 0)
                index = step + flipped_subindex;
            }

            let char = self
                .seed
                .chars()
                .skip(index - 1)
                .next()
                .expect("Failed to get index from seed");

            buffer.push(char);
        }

        buffer
    }
}

// Returns (step, length)
//
// Used an online solver and GPT to work out how to untangle the equation - Not my work, but i
// learned a lot :) Not as unnescessary as i thought. It went from 200ms to 2.866µs!
//
// See old code below
fn find_step_of_index(index: usize) -> (usize, usize) {
    let step = (((1.0 + 8.0 * index as f64).sqrt() - 1.0) / 2.0).ceil() as usize;
    let length = step * (step + 1) / 2;
    (step, length)
}

// I think this is possible to shrink down, so we don't have to loop over each step - Seems
// unnescessary
#[allow(unused)]
fn old_find_step_of_index(index: usize) -> (usize, usize) {
    let mut step = 0;
    let mut length = 0;
    while length < index {
        step += 1;
        length = step * (step + 1) / 2;
    }

    (step, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r#"Seed: abcde
Password start: 60
Password length: 8"#;

    #[test]
    fn solution1() {
        assert_eq!(
            WordPass::from_str(INPUT1).unwrap().find_password(0),
            "dceacbed".to_string()
        );
    }

    #[test]
    fn solution2() {
        const OFFSET: usize = 100000000000000;

        assert_eq!(
            WordPass::from_str(INPUT1).unwrap().find_password(OFFSET),
            "edebcaac".to_string()
        )
    }
}
