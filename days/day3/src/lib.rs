use std::{collections::HashSet, str::FromStr};

use derive_more::{Display, Error};

#[derive(Display, Debug, Error)]
pub enum Error {
    #[display("Invalid character '{_0}'")]
    Parse(#[error(ignore)] char),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Tree,
    Ground,
}

impl TryFrom<char> for Tile {
    type Error = Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        let res = match value {
            '.' => Self::Ground,
            '#' => Self::Tree,
            c => return Err(Error::Parse(c)),
        };

        Ok(res)
    }
}

pub struct Forest {
    tiles: Vec<Vec<Tile>>,
    trees: Vec<[usize; 2]>,
    height: usize,
    width: usize,
}

impl FromStr for Forest {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tiles = s
            .lines()
            .map(|line| {
                line.chars()
                    .map(Tile::try_from)
                    .collect::<Result<Vec<Tile>, Error>>()
            })
            .collect::<Result<Vec<Vec<Tile>>, Error>>()?;

        let trees = tiles
            .iter()
            .enumerate()
            .flat_map(|(row, tiles)| {
                tiles
                    .iter()
                    .enumerate()
                    .filter_map(move |(column, tile)| tile.eq(&Tile::Tree).then(|| [row, column]))
            })
            .collect();

        let height = tiles.len();
        let width = tiles.first().unwrap().len();

        Ok(Self {
            tiles,
            trees,
            height,
            width,
        })
    }
}

impl Forest {
    fn get_pos(&self, row: usize, column: usize) -> Option<&Tile> {
        self.tiles.get(row).and_then(|row| row.get(column))
    }

    fn get_tree(&self, row: usize, column: usize) -> bool {
        self.get_pos(row, column)
            .is_some_and(|tile| *tile == Tile::Tree)
    }

    pub fn find_squares(&self) -> usize {
        // Down and right method

        let mut count = 0;

        for row in 0..self.height {
            for column in 0..self.width {
                if !self.get_tree(row, column) {
                    continue;
                }

                // Find the next tree below the current one
                for n_row in (row + 1)..self.height {
                    if !self.get_tree(n_row, column) {
                        continue;
                    }

                    let n_column = column + row.abs_diff(n_row);

                    // Do we have trees to the right of the two trees already found -> Then it's a square

                    // Right of the top tree
                    if !self.get_tree(row, n_column) {
                        continue;
                    }

                    // Right of the bottom tree
                    if !self.get_tree(n_row, n_column) {
                        continue;
                    }

                    // We have found a square!
                    count += 1
                }
            }
        }

        count
    }

    pub fn find_rotated_squares(&self) -> usize {
        let mut found = HashSet::new();

        for (idx, &[y1, x1]) in self.trees.iter().enumerate() {
            for &[y2, x2] in &self.trees[(idx + 1)..] {
                let Some(dx) = x2.checked_sub(x1) else {
                    continue;
                };

                let Some(dy) = y2.checked_sub(y1) else {
                    continue;
                };

                // Check counter-clockwise

                // Calculate next corner
                'counter: {
                    let Some(c_column) = x2.checked_sub(dy) else {
                        break 'counter;
                    };
                    let c_row = y2 + dx;

                    // Calculate last corner
                    let Some(d_column) = x1.checked_sub(dy) else {
                        break 'counter;
                    };
                    let d_row = y1 + dx;

                    if self.get_tree(c_row, c_column) && self.get_tree(d_row, d_column) {
                        let mut square = [(x1, y1), (x2, y2), (c_column, c_row), (d_column, d_row)];
                        square.sort();
                        found.insert(square);
                    }
                }

                // Check clockwise

                let c_column = x2 + dy;
                let Some(c_row) = y2.checked_sub(dx) else {
                    continue;
                };

                let d_column = x1 + dy;
                let Some(d_row) = y1.checked_sub(dx) else {
                    continue;
                };

                if self.get_tree(c_row, c_column) && self.get_tree(d_row, d_column) {
                    let mut square = [(x1, y1), (x2, y2), (c_column, c_row), (d_column, d_row)];
                    square.sort();
                    found.insert(square);
                }
            }
        }

        found.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_GRID: &str = r#"#####
#####
#####
#####
#####"#;

    const PARTIAL_GRID: &str = r#"#.#.#
.....
#.#.#
.....
#.#.#"#;

    const MESSY_GRID: &str = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;

    const ROTATED_FULL: &str = r#"#######
#######
#######
#######
#######
#######
#######"#;

    const SPARSE: &str = r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#;

    const SPARSE_ROTATED: &str = r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#;

    const ROTATED: &str = r#"....#..
.......
#......
.......
......#
.......
..#...."#;

    #[test]
    fn solution1() {
        assert_eq!(Forest::from_str(FULL_GRID).unwrap().find_squares(), 30);
        assert_eq!(Forest::from_str(PARTIAL_GRID).unwrap().find_squares(), 5);
        assert_eq!(Forest::from_str(MESSY_GRID).unwrap().find_squares(), 1);
    }

    #[test]
    fn solution2() {
        let forest = Forest::from_str(ROTATED_FULL).unwrap();
        let rotated = forest.find_rotated_squares();
        assert_eq!(rotated, 196);

        let forest = Forest::from_str(SPARSE).unwrap();
        let rotated = forest.find_rotated_squares();
        assert_eq!(rotated, 6);

        let forest = Forest::from_str(SPARSE_ROTATED).unwrap();
        let rotated = forest.find_rotated_squares();
        assert_eq!(rotated, 6);

        let forest = Forest::from_str(ROTATED).unwrap();
        let rotated = forest.find_rotated_squares();
        assert_eq!(rotated, 1);
    }
}
