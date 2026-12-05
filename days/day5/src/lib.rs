use std::{collections::HashSet, num::ParseIntError, str::FromStr};

use derive_more::{Display, Error, From};

const RADIX: u32 = 10;

#[derive(Debug, Display, Error, From)]
pub enum Error {
    Parse(#[error(ignore)] String),
    ParseInt(ParseIntError),
}

#[derive(Debug)]
pub enum Button {
    Number(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let button = s.trim_matches(|c| c == '[' || c == ']');

        let button_opt = if button.contains('*') {
            let number = button.chars().nth(1);
            parse_char(number).map(Button::Multiply)
        } else if button.contains('/') {
            let number = button.chars().nth(1);
            parse_char(number).map(Button::Divide)
        } else if button.contains("->") {
            let mut chars = button.chars();
            let a = chars.nth(0);
            let b = chars.nth(2);
            parse_char(a)
                .zip(parse_char(b))
                .map(|(a, b)| Button::Replace(a, b))
        } else if button.contains("oct") {
            Some(Button::Octal)
        } else if button.contains("bksp") {
            Some(Button::Backspace)
        } else {
            Some(Button::Number(button.parse::<u32>()?))
        };

        button_opt.ok_or_else(|| Error::Parse(button.to_string()))
    }
}

fn parse_char(c: Option<char>) -> Option<u32> {
    c.map(|c| c.to_digit(RADIX)).flatten()
}

impl Button {
    fn apply_to_input(&self, input: u32) -> u32 {
        match self {
            Self::Number(number) => input * 10 + number,
            Self::Multiply(number) => input * number,
            Self::Divide(number) => input / number,
            Self::Replace(a, b) => replace_digit(input, *a, *b),
            Self::Octal => digit_to_octal(input),
            Self::Backspace => input / 10,
        }
    }
}

fn replace_digit(mut input: u32, from: u32, to: u32) -> u32 {
    let mut result = 0;
    let mut place = 1;

    loop {
        let digit = input % 10;
        let digit = if digit == from { to } else { digit };

        result += digit * place;
        input /= 10;

        if input == 0 {
            break;
        }

        place *= 10;
    }

    result
}

fn digit_to_octal(input: u32) -> u32 {
    let mut quot = input / 8;
    let mut rem = input % 8;
    let mut scalar = 10;
    let mut result = rem;

    while quot > 0 {
        rem = quot % 8;
        quot = quot / 8;
        result += rem * scalar;
        scalar *= 10;
    }

    result
}

pub struct Microwave(Vec<Button>);

impl FromStr for Microwave {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let button = s
            .split_ascii_whitespace()
            .map(Button::from_str)
            .collect::<Result<Vec<Button>, Error>>()?;
        Ok(Self(button))
    }
}

impl Microwave {
    /// Optimized solution specifically for solution 2
    ///
    /// Got a hint from a comment on reddit, that inspired this, which runs 6x faster than the
    /// all-in-one solution below
    pub fn find_numbers_summed(&self) -> u32 {
        let mut numbers_found = [false; 10_000];
        numbers_found[0] = true;
        let mut queue = vec![0];

        let mut running_sum = 0;

        loop {
            let Some(input) = queue.pop() else {
                break;
            };

            // Apply each button to the number, to see if we find new numbers
            for button in &self.0 {
                // Apply input to the current number
                let index = button.apply_to_input(input);

                // Get the new number boolean, so we can update it, if it wasn't found
                let Some(number) = numbers_found.get_mut(index as usize) else {
                    continue;
                };

                // Number was already found
                if *number {
                    continue;
                }

                // Update the number as found and add it to the queue and sum
                *number = true;
                queue.push(index);
                running_sum += index;
            }
        }

        running_sum
    }

    /// All in one solution - Can be used for both solution 1 and 2
    pub fn find_all_possible_numbers_recursively_summed(
        &self,
        screen_limit: Option<u32>,
        depth_limit: Option<u32>,
    ) -> u32 {
        let buttons = &self.0;
        let mut found_numbers = HashSet::new();
        let screen = 0;

        Self::find_numbers_recursive(
            buttons,
            &mut found_numbers,
            &screen_limit,
            screen,
            &depth_limit,
            1,
        );

        found_numbers.iter().sum()
    }

    fn find_numbers_recursive(
        buttons: &Vec<Button>,
        found_numbers: &mut HashSet<u32>,
        screen_limit: &Option<u32>,
        screen: u32,
        depth_limit: &Option<u32>,
        depth: u32,
    ) {
        if depth_limit.is_some_and(|limit| depth > limit) {
            return;
        }

        for button in buttons {
            let new_screen = button.apply_to_input(screen);

            if screen_limit.is_some_and(|limit| get_digit_length(new_screen) > limit) {
                continue;
            }

            if !found_numbers.insert(new_screen) {
                continue;
            }

            Self::find_numbers_recursive(
                buttons,
                found_numbers,
                screen_limit,
                new_screen,
                depth_limit,
                depth + 1,
            );
        }
    }
}

fn get_digit_length(n: u32) -> u32 {
    n.checked_ilog10().unwrap_or(0) + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

    #[test]
    fn solution1() {
        assert_eq!(
            Microwave::from_str(INPUT1)
                .unwrap()
                .find_all_possible_numbers_recursively_summed(None, Some(3)),
            4268
        )
    }

    #[test]
    fn solution2_general() {
        assert_eq!(
            Microwave::from_str(INPUT1)
                .unwrap()
                .find_all_possible_numbers_recursively_summed(Some(4), None),
            35332647
        )
    }

    #[test]
    fn solution2_optimized() {
        assert_eq!(
            Microwave::from_str(INPUT1).unwrap().find_numbers_summed(),
            35332647
        )
    }
}
