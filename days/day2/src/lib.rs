use std::str::FromStr;

use derive_more::{Display, Error};

#[derive(Display, Debug, Error)]
pub enum Error {
    Parse(#[error(ignore)] String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Instruction {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl TryFrom<char> for Instruction {
    type Error = Error;

    fn try_from(value: char) -> Result<Self, Error> {
        let res = match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            i => return Err(Error::Parse(format!("Unknown instruction '{i}'"))),
        };

        Ok(res)
    }
}

impl Instruction {
    fn distance_between(&self, rhs: &Self) -> usize {
        let last_pos = *self as i32;
        let next_pos = *rhs as i32;

        if last_pos > next_pos {
            let diff = last_pos.abs_diff(next_pos) as usize;
            6 - diff
        } else if last_pos < next_pos {
            last_pos.abs_diff(next_pos) as usize
        } else {
            6
        }
    }
}

pub struct Program(Vec<Instruction>);

impl FromStr for Program {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let list: Result<Vec<Instruction>, Error> =
            s.trim().chars().map(Instruction::try_from).collect();

        Ok(Self(list?))
    }
}

impl Program {
    pub fn find_distance_travelled(&self) -> usize {
        let mut last_instruction = &Instruction::Red;
        let mut distance_travelled = 0;

        for instruction in &self.0 {
            let distance_between = last_instruction.distance_between(instruction);

            distance_travelled += distance_between;
            last_instruction = instruction;
        }

        distance_travelled
    }

    pub fn find_max_distance_possible(&self) -> usize {
        let mut last_instruction = Instruction::Red;
        let mut distance_travelled = 0;

        let mut program = self.0.clone();

        while program.len() > 0 {
            // Count and remove all elements of the same instruction type
            let current_length = program.len();
            program.retain(|ins| *ins != last_instruction);
            let new_length = program.len();

            let removed = current_length.abs_diff(new_length);
            distance_travelled += 6 * removed;

            // Find next best instruction
            let Some((&next_instruction, _)) = program
                .iter()
                .map(|ins| (ins, ins.distance_between(&last_instruction)))
                .max_by(|(_, a), (_, b)| b.cmp(a))
            else {
                continue;
            };

            // remove first instance of the next best instruction
            let index = program
                .iter()
                .position(|ins| *ins == next_instruction)
                .unwrap();
            program.remove(index);

            distance_travelled += last_instruction.distance_between(&next_instruction);

            last_instruction = next_instruction
        }

        distance_travelled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r#"roygbv"#; // 11
    const INPUT2: &str = r#"vbgyor"#; // 30
    const INPUT3: &str = r#"vvvvvv"#; // 35

    #[test]
    fn solution1() {
        assert_eq!(
            Program::from_str(INPUT1).unwrap().find_distance_travelled(),
            11
        );
        println!();
        assert_eq!(
            Program::from_str(INPUT2).unwrap().find_distance_travelled(),
            30
        );
        println!();
        assert_eq!(
            Program::from_str(INPUT3).unwrap().find_distance_travelled(),
            35
        );
    }

    // Solution2 tests
    const INPUT4: &str = r#"vrvbvg"#; // 33
    const INPUT5: &str = r#"groovyyoyo"#; // 55
    const INPUT6: &str = r#"roygbvroygbvroygbv"#; // 103

    #[test]
    fn solution2() {
        assert_eq!(
            Program::from_str(INPUT4)
                .unwrap()
                .find_max_distance_possible(),
            33
        );
        println!();
        assert_eq!(
            Program::from_str(INPUT5)
                .unwrap()
                .find_max_distance_possible(),
            55
        );
        println!();
        assert_eq!(
            Program::from_str(INPUT6)
                .unwrap()
                .find_max_distance_possible(),
            103
        );
    }
}
