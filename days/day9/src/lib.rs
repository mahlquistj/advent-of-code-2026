use std::{collections::HashMap, str::FromStr};

use derive_more::{Display, Error};

type InsertsCache = HashMap<(usize, usize), Option<Trace>>;

#[derive(Debug, Display, Error)]
pub enum Error {
    Parse(#[error(ignore)] String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    fn translate(&self, row: usize, column: usize) -> Option<(usize, usize)> {
        match self {
            Direction::Up => row.checked_sub(1).map(|r| (r, column)),
            Direction::Down => Some((row + 1, column)),
            Direction::Left => column.checked_sub(1).map(|c| (row, c)),
            Direction::Right => Some((row, column + 1)),
        }
    }

    pub fn opposite(&self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trace {
    Damaged,
    Obstruction,
    Vertical,
    Horizontal,
    CornerDownRight,
    CornerDownLeft,
    CornerUpRight,
    CornerUpLeft,
}

impl TryFrom<char> for Trace {
    type Error = Error;

    fn try_from(s: char) -> Result<Self, Self::Error> {
        let res = match s {
            '.' => Trace::Damaged,
            '#' => Trace::Obstruction,
            '|' => Trace::Vertical,
            '-' => Trace::Horizontal,
            'F' => Trace::CornerDownRight,
            '7' => Trace::CornerDownLeft,
            'L' => Trace::CornerUpRight,
            'J' => Trace::CornerUpLeft,
            _ => return Err(Error::Parse(s.to_string())),
        };
        Ok(res)
    }
}

impl Trace {
    pub fn is_solved(&self) -> bool {
        !matches!(*self, Self::Damaged | Self::Obstruction)
    }

    pub fn is_damaged(&self) -> bool {
        *self == Self::Damaged
    }

    pub fn is_obstruction(&self) -> bool {
        *self == Self::Obstruction
    }

    // Returns the amount of time it takes to print a trace in microseconds
    pub fn print_time(&self) -> usize {
        match self {
            Self::Damaged | Self::Obstruction => 0,
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::CornerDownRight => 5,
            Self::CornerDownLeft => 7,
            Self::CornerUpRight => 11,
            Self::CornerUpLeft => 13,
        }
    }

    // Takes in [up, down, left, right] and returns a *single* candidate if found
    pub fn get_candidate(directions: [bool; 4]) -> Option<Self> {
        match directions {
            // We can only go up and down
            [true, true, false, false] => Some(Self::Vertical),
            // We can only go left and right
            [false, false, true, true] => Some(Self::Horizontal),
            // We can only go down and right
            [false, true, false, true] => Some(Self::CornerDownRight),
            // We can only go down and left
            [false, true, true, false] => Some(Self::CornerDownLeft),
            // We can only go up and right
            [true, false, false, true] => Some(Self::CornerUpRight),
            // We can only go up and left
            [true, false, true, false] => Some(Self::CornerUpLeft),
            _ => None,
        }
    }

    pub fn possible_directions(&self) -> Option<[Direction; 2]> {
        let res = match self {
            Self::Vertical => [Direction::Up, Direction::Down],
            Self::Horizontal => [Direction::Left, Direction::Right],
            Self::CornerDownRight => [Direction::Down, Direction::Right],
            Self::CornerDownLeft => [Direction::Down, Direction::Left],
            Self::CornerUpRight => [Direction::Up, Direction::Right],
            Self::CornerUpLeft => [Direction::Up, Direction::Left],
            _ => return None,
        };

        Some(res)
    }

    pub fn from_directions(from: &Direction, to: &Direction) -> Option<Self> {
        let dir = match (from, to) {
            (Direction::Down, Direction::Down) | (Direction::Up, Direction::Up) => Self::Vertical,
            (Direction::Right, Direction::Right) | (Direction::Left, Direction::Left) => {
                Self::Horizontal
            }
            (Direction::Up, Direction::Right) | (Direction::Left, Direction::Down) => {
                Self::CornerDownRight
            }
            (Direction::Up, Direction::Left) | (Direction::Right, Direction::Down) => {
                Self::CornerDownLeft
            }
            (Direction::Down, Direction::Right) | (Direction::Left, Direction::Up) => {
                Self::CornerUpRight
            }
            (Direction::Down, Direction::Left) | (Direction::Right, Direction::Up) => {
                Self::CornerUpLeft
            }
            // Opposing directions
            _ => return None,
        };
        Some(dir)
    }

    pub fn connects_from(&self, direction: Direction) -> bool {
        match direction {
            Direction::Up => matches!(
                self,
                Self::Vertical | Self::CornerDownRight | Self::CornerDownLeft
            ),
            Direction::Down => matches!(
                self,
                Self::Vertical | Self::CornerUpRight | Self::CornerUpLeft
            ),
            Direction::Left => matches!(
                self,
                Self::Horizontal | Self::CornerDownRight | Self::CornerUpRight
            ),
            Direction::Right => matches!(
                self,
                Self::Horizontal | Self::CornerDownLeft | Self::CornerUpLeft
            ),
        }
    }

    pub fn char(&self) -> char {
        match self {
            Self::Damaged => '.',
            Self::Obstruction => '#',
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::CornerDownRight => 'F',
            Self::CornerDownLeft => '7',
            Self::CornerUpRight => 'L',
            Self::CornerUpLeft => 'J',
        }
    }
}

fn time_position_factor(row: usize, column: usize) -> usize {
    let row = row + 1;
    row + (column * 1000)
}

#[derive(Clone)]
pub struct MainBoard(Vec<Vec<Trace>>);

impl FromStr for MainBoard {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let board = s
            .lines()
            .map(|line| {
                line.chars()
                    .map(Trace::try_from)
                    .collect::<Result<Vec<Trace>, Error>>()
            })
            .collect::<Result<Vec<Vec<Trace>>, Error>>()?;

        Ok(Self(board))
    }
}

impl MainBoard {
    pub fn calculate_board_print_time(&self) -> usize {
        let mut total_time = 0;

        let rows = self.0.len();
        let Some(columns) = self.0.get(0).map(Vec::len) else {
            eprintln!("Empty board - Returning 0");
            return 0;
        };

        for row in 0..rows {
            for column in 0..columns {
                let trace_time = self.0[row][column].print_time();
                let position_factor = time_position_factor(row, column);
                total_time += trace_time * position_factor
            }
        }

        total_time
    }

    pub fn get(&self, row: usize, column: usize) -> Option<&Trace> {
        self.0.get(row).and_then(|row| row.get(column))
    }

    pub fn replace(&mut self, row: usize, column: usize, with: Trace) {
        if let Some(trace) = self.0.get_mut(row).and_then(|row| row.get_mut(column)) {
            *trace = with
        }
    }

    // Returns (rows, columns)
    pub fn dimensions(&self) -> (usize, usize) {
        let rows = self.0.len();
        let columns = self.0.get(0).map(Vec::len).unwrap_or(0);
        (rows, columns)
    }

    // Solves every trace on the board that can be solved deterministically based on the neighbours
    pub fn solve_board_deterministic(&mut self) {
        let (rows, columns) = self.dimensions();

        loop {
            let mut changed = false;

            for row in 0..rows {
                for column in 0..columns {
                    let Some(trace) = self.get(row, column) else {
                        unreachable!("{row},{column} is out of bounds!");
                    };

                    if *trace != Trace::Damaged {
                        continue;
                    }

                    // We could use an iterator here, but since allocation is slower and we know
                    // that there are always exactly 4 directions to check, we just use arrays.
                    let above = Direction::Up
                        .translate(row, column)
                        .and_then(|(r, c)| self.get(r, c));
                    let below = Direction::Down
                        .translate(row, column)
                        .and_then(|(r, c)| self.get(r, c));
                    let left = Direction::Left
                        .translate(row, column)
                        .and_then(|(r, c)| self.get(r, c));
                    let right = Direction::Right
                        .translate(row, column)
                        .and_then(|(r, c)| self.get(r, c));

                    let valid_directions = [
                        // Check above
                        above.is_some_and(|t| t.connects_from(Direction::Up)),
                        // Check below
                        below.is_some_and(|t| t.connects_from(Direction::Down)),
                        // Check left
                        left.is_some_and(|t| t.connects_from(Direction::Left)),
                        // Check right
                        right.is_some_and(|t| t.connects_from(Direction::Right)),
                    ];

                    let damaged_directions = [
                        above.is_some_and(Trace::is_damaged),
                        below.is_some_and(Trace::is_damaged),
                        left.is_some_and(Trace::is_damaged),
                        right.is_some_and(Trace::is_damaged),
                    ];

                    let combined = [
                        valid_directions[0] || damaged_directions[0],
                        valid_directions[1] || damaged_directions[1],
                        valid_directions[2] || damaged_directions[2],
                        valid_directions[3] || damaged_directions[3],
                    ];

                    let Some(candidate) = Trace::get_candidate(valid_directions)
                        .or_else(|| Trace::get_candidate(combined))
                    else {
                        continue;
                    };

                    self.0[row][column] = candidate;
                    changed = true;
                }
            }

            if !changed {
                break;
            }
        }
    }

    // I solved most of this myself, but had to get help on how to optimize it as it ran for AGES.
    //
    // I know there is a way faster way, but i couldn't really understand it when i read through it,
    // so i'm keeping this.
    //
    pub fn solve_board_recursively(&mut self) {
        // Solve board deterministically first to solve as many traces as possible
        self.solve_board_deterministic();

        // The finished loop must pass through every cell that is not an obstruction.
        let required_traces = self
            .0
            .iter()
            .map(|row| row.iter())
            .flatten()
            .filter(|t| !t.is_obstruction())
            .count();

        // Find the first solved trace we can start at
        let (start_row, start_column, start_trace) = self
            .0
            .iter()
            .enumerate()
            .map(|(row, row_traces)| {
                row_traces
                    .iter()
                    .enumerate()
                    .map(move |(col, trace)| (row, col, trace))
            })
            .flatten()
            .find(|(_, _, t)| t.is_solved())
            .expect("No solved traces to start from");

        let start_at = (start_row, start_column);

        let dimensions = self.dimensions();

        // Allocate space on a hash-based stack
        let mut stack = InsertsCache::with_capacity(dimensions.0 * dimensions.1);

        // Add starting position and trace to stack
        stack.insert(start_at, Some(*start_trace));

        // Since the solved board should form a loop, we can guarantee that any of the
        // possible_directions from the starting trace should work
        let start_direction = start_trace
            .possible_directions()
            .expect("Invalid starting trace")[0];

        println!("Starting at {start_at:?}");

        let success =
            self.traverse_neighbours(&start_at, &start_at, start_direction, &required_traces);

        if !success {
            panic!("Failed to solve board");
        }

        for ((row, column), trace_opt) in stack {
            let Some(trace) = trace_opt else {
                continue;
            };
            self.0[row][column] = trace;
        }
    }

    fn traverse_neighbours(
        &mut self,
        start_at: &(usize, usize),
        last_pos: &(usize, usize),
        current_direction: Direction,
        required_traces: &usize,
    ) -> bool {
        let Some(current_pos) = current_direction.translate(last_pos.0, last_pos.1) else {
            // Invalid position, return false
            return false;
        };

        let Some(&real_trace) = self.get(current_pos.0, current_pos.1) else {
            // Failed to get trace, return false
            return false;
        };

        if real_trace.is_obstruction() {
            return false;
        }

        if real_trace.is_solved() && !real_trace.connects_from(current_direction) {
            return false;
        }

        // Check the "win" condition. Returning to the start only counts when the loop
        // actually covered every single cell on the board.
        if current_pos == *start_at {
            return self
                .0
                .iter()
                .map(|row| row.iter())
                .flatten()
                .filter(|t| t.is_solved())
                .count()
                == *required_traces;
        }

        // We allocate every run for now - Should probably find a better solution..
        let directions = real_trace
            .possible_directions()
            .map(|s| s.to_vec())
            .unwrap_or_else(|| Direction::ALL.to_vec());

        let mut success = false;

        for direction in directions {
            if real_trace.is_damaged() {
                let Some(trace) = Trace::from_directions(&current_direction, &direction) else {
                    continue;
                };

                // Insert new trace if it's damaged
                self.replace(current_pos.0, current_pos.1, trace);
            };

            // Had to resort to getting help for the 'stranded' check, as the original version ran
            // for potentially hours
            let result = !self.stranded(&current_pos)
                && self.traverse_neighbours(start_at, &current_pos, direction, required_traces);

            if !result {
                continue;
            }

            success = true;
            break;
        }

        if !success {
            self.replace(current_pos.0, current_pos.1, real_trace);
        }

        return success;
    }

    fn open_sides(&self, pos: &(usize, usize)) -> usize {
        Direction::ALL
            .iter()
            .filter(|&direction| {
                let Some(translated) = direction.translate(pos.0, pos.1) else {
                    return false;
                };

                match self.get(translated.0, translated.1) {
                    Some(t) if t.is_damaged() => true,
                    Some(t) => t.connects_from(*direction),
                    None => false,
                }
            })
            .count()
    }

    fn stranded(&self, pos: &(usize, usize)) -> bool {
        Direction::ALL.iter().any(|direction| {
            let Some(translated) = direction.translate(pos.0, pos.1) else {
                return false;
            };
            match self.get(translated.0, translated.1) {
                Some(trace) if trace.is_damaged() => self.open_sides(&translated) < 2,
                _ => false,
            }
        })
    }

    // Debug
    fn print(&self) {
        let string = self
            .0
            .iter()
            .map(|s| s.iter().map(Trace::char).collect::<String>())
            .collect::<Vec<String>>()
            .join("\n");

        println!("{string}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL_BOARD: &str = r#"F-7
|#|
L-J"#;

    const BIG_BOARD: &str = r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."#;

    #[test]
    fn solution1() {
        let mut board = MainBoard::from_str(SMALL_BOARD).unwrap();
        board.solve_board_deterministic();
        board.print();
        assert_eq!(board.calculate_board_print_time(), 50104);

        let mut board = MainBoard::from_str(BIG_BOARD).unwrap();
        board.solve_board_deterministic();
        board.print();
        assert_eq!(board.calculate_board_print_time(), 1853455);
    }

    #[test]
    fn solution2() {
        let mut board = MainBoard::from_str(BIG_BOARD).unwrap();
        board.solve_board_recursively();
        board.print();
        assert_eq!(board.calculate_board_print_time(), 2663193);
    }
}
