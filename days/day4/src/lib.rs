use std::str::FromStr;

use derive_more::{Display, Error};

#[derive(Debug, Display, Error)]
pub enum Error {
    ParseColor(#[error(ignore)] char),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Color {
    None,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        let color = match value {
            '?' => Self::None,
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            t => return Err(Error::ParseColor(t)),
        };

        Ok(color)
    }
}

impl Color {
    fn is_none(&self) -> bool {
        *self == Self::None
    }
}

#[derive(Clone)]
pub struct Barcode(Vec<Color>);

impl FromStr for Barcode {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let colors = s
            .chars()
            .map(Color::try_from)
            .collect::<Result<Vec<Color>, Error>>()?;
        Ok(Self(colors))
    }
}

impl Barcode {
    fn required_instructions_to_repair(&self) -> usize {
        let mut instructions = 1;
        let colors = &self.0;
        let mut cache: Vec<&Color> = Vec::with_capacity(colors.len());

        loop {
            // If we reach instruction-count higher than the length of the barcode, we want to know,
            // as this should not happen!
            if instructions > colors.len() {
                panic!(
                    "Instruction count is over barcode length for barcode {:?}",
                    colors
                );
            }

            // Always clear cache when we try a higher instruction count
            cache.retain(|_| false);

            let mut current_instruction = 0;

            let mut failed = false;

            for color in colors {
                match cache.get_mut(current_instruction) {
                    Some(cached_color) => {
                        if cached_color.is_none() {
                            *cached_color = color;
                        // If the color is none, or the color matches the cached one, we do nothing!
                        } else if !(color.is_none() || *cached_color == color) {
                            failed = true;
                            break;
                        }
                    }
                    None => {
                        cache.insert(current_instruction, color);
                    }
                }

                // Increment instruction
                if current_instruction == (instructions - 1) {
                    current_instruction = 0
                } else {
                    current_instruction += 1;
                }
            }

            if failed {
                instructions += 1;
                continue;
            }

            break;
        }

        instructions
    }
}

pub struct Containers(Vec<Barcode>);

impl FromStr for Containers {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let barcodes = s
            .lines()
            .map(Barcode::from_str)
            .collect::<Result<Vec<Barcode>, Error>>()?;

        Ok(Self(barcodes))
    }
}

impl Containers {
    pub fn find_required_instructions_to_repair(&self) -> usize {
        self.0
            .iter()
            .map(Barcode::required_instructions_to_repair)
            .sum()
    }

    pub fn find_required_instructions_to_repair_merged_barcode(&self) -> usize {
        let merged = Barcode(
            self.0
                .clone()
                .into_iter()
                .map(|barcode| barcode.0)
                .flatten()
                .collect(),
        );

        merged.required_instructions_to_repair()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#;

    const INPUT2: &str = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#;

    #[test]
    fn solution_1() {
        assert_eq!(
            Containers::from_str(INPUT1)
                .unwrap()
                .find_required_instructions_to_repair(),
            16
        );
    }

    #[test]
    fn solution_2() {
        assert_eq!(
            Containers::from_str(INPUT2)
                .unwrap()
                .find_required_instructions_to_repair_merged_barcode(),
            16
        );
    }
}
