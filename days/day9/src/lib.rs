use std::{collections::HashMap, str::FromStr};

use derive_more::{Display, Error};

type InsertsCache = HashMap<(usize, usize), Trace>;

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
            Self::Right => Self::Down,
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

    pub fn connects(&self, direction: Direction) -> bool {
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
                        above.is_some_and(|t| t.connects(Direction::Up)),
                        // Check below
                        below.is_some_and(|t| t.connects(Direction::Down)),
                        // Check left
                        left.is_some_and(|t| t.connects(Direction::Left)),
                        // Check right
                        right.is_some_and(|t| t.connects(Direction::Right)),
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

    pub fn solve_board_recursively(&mut self) {
        // Solve board deterministically first to solve as many traces as possible
        self.solve_board_deterministic();

        // Cound all *currently* solved traces
        let all_solved_traces = self
            .0
            .iter()
            .map(|row| row.iter())
            .flatten()
            .filter(|t| t.is_solved())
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
        // Allocate space on a stack for all unknown/unsolved parts
        let mut stack =
            InsertsCache::with_capacity((dimensions.0 * dimensions.1) - all_solved_traces);

        let start_direction = start_trace
            .possible_directions()
            .expect("Invalid starting trace")[0];

        println!("Starting at {start_at:?}");

        self.traverse_neighbours(
            &start_at,
            start_at,
            start_trace,
            start_direction,
            &all_solved_traces,
            &mut stack,
        );

        for ((row, column), trace) in stack {
            self.0[row][column] = trace;
        }
    }

    fn traverse_neighbours(
        &self,
        start_at: &(usize, usize),
        current_pos: (usize, usize),
        current_trace: &Trace,
        current_direction: Direction,
        solved_traces: &usize,
        stack: &mut InsertsCache,
    ) -> bool {
        println!("Traversing{current_pos:?}");

        let stack_size = stack.len();

        if *start_at == current_pos && stack_size != 0 {
            if self.0.len() - stack_size == *solved_traces {
                return true;
            }

            return false;
        }

        // We allocate every run for now - Should probably find a better solution..
        let directions = if current_trace.is_solved() {
            current_trace
                .possible_directions()
                .expect("No valid directions")
                .to_vec()
        } else {
            Direction::ALL.to_vec()
        };

        let mut success = false;

        for direction in directions {
            // Don't go backwards
            if direction == current_direction.opposite() {
                println!("Tried to go in the opposite direction ({direction:?}) - continue");
                continue;
            }

            println!("Trying to go {direction:?}");

            let Some(pos) = direction.translate(current_pos.0, current_pos.1) else {
                println!("  Position did not exist");
                continue;
            };

            // Never go back to a position we have within the stack
            if stack.contains_key(&pos) {
                println!("  Position was already in stack");
                return false;
            }

            let Some(trace) = self.get(pos.0, pos.1) else {
                println!("  Unable to get trace");
                continue;
            };

            println!("  Trace is: {}", trace.char());

            // If the next trace is an obstruction, we don't want to traverse it
            if trace.is_obstruction() {
                println!("  Trace was obstruction");
                continue;
            }

            // Insert the trace into the stack if not solved yet
            if !trace.is_solved() {
                println!("  Added trace to stack");
                stack.insert(pos, *trace);
            }

            // Traverse
            let result =
                self.traverse_neighbours(start_at, pos, trace, direction, solved_traces, stack);

            // If traversal was not successful, remove the trace from the stack and continue
            if !result {
                println!("  Not successful");
                stack.remove(&pos);
                continue;
            }

            println!("  Successful");

            success = true
        }

        return success;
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
