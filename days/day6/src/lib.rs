use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    num::ParseIntError,
    str::FromStr,
};

use derive_more::{Display, Error, From};

#[derive(Debug, Display, Error, From)]
pub enum Error {
    Parse(#[error(ignore)] String),
    ParseInt(ParseIntError),
}

#[derive(Debug, Display, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[display("{x},{y}")]
pub struct Coordinate {
    x: isize,
    y: isize,
}

impl Coordinate {
    pub fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    // 0 = Identity
    // 1 = 90 Clockwise
    // 2 = 180
    // 3 = 270 Clockwise
    // 4 = Mirrored
    // 5 = Mirrored 90
    // 6 = Mirrored 180
    // 7 = Mirrored 270
    fn apply_all_rotations(&self, pivot: Coordinate) -> [Coordinate; 8] {
        let px = pivot.x;
        let py = pivot.y;

        let x = self.x - pivot.x;
        let y = self.y - pivot.y;

        [
            // Identity
            (x, y),
            // 90 Clockwise
            (y, -x),
            // 180
            (-x, -y),
            // 270 Clockwise
            (-y, x),
            // Mirrored
            (-x, y),
            // Mirrored 90
            (y, x),
            // Mirrored 180
            (x, -y),
            // Mirrored 270
            (-y, -x),
        ]
        .map(|(x, y)| Self::new(x + px, y + py))
    }
}

#[derive(Debug)]
pub struct LookupGrid {
    coord_to_id: BTreeMap<Coordinate, usize>,
    id_to_coord: BTreeMap<usize, Coordinate>,
}

impl LookupGrid {
    pub fn new(nodes: &HashMap<usize, [Option<usize>; 4]>) -> Self {
        let mut grid = Self {
            coord_to_id: BTreeMap::new(),
            id_to_coord: BTreeMap::new(),
        };

        let node_count = nodes.len();

        let corner = nodes
            .iter()
            .find_map(|(id, connections)| {
                (connections.iter().filter(|o| o.is_some()).count() == 2).then_some(id)
            })
            .unwrap();

        let width = node_count.isqrt();

        // Initialize grid with only zeroes
        grid.insert(*corner, Coordinate { x: 0, y: 0 }); // Map the corner

        let mut queue = VecDeque::with_capacity(width);
        queue.push_front(corner);

        let max_axis = (width - 1) as isize;

        let mut d = 0;

        while grid.len() < node_count {
            let queue_length = queue.len();

            // Reset coordinate to match next batch
            d += 1;
            let start_x = d.min(max_axis);
            let start_y = d - start_x;
            let mut placed = 0isize; // reset at top of each round, alongside start_x/start_y

            for _ in 0..queue_length {
                let Some(next) = queue.pop_back() else {
                    break;
                };

                let mut connections = nodes
                    .get(next)
                    .unwrap()
                    .iter()
                    // We only want actual connections
                    .filter_map(|connection| connection.as_ref())
                    .collect::<Vec<&usize>>();

                connections.sort_by(|a, b| {
                    // Use count < 4 to also sort corners
                    let a_is_edge =
                        nodes.get(a).unwrap().iter().filter(|i| i.is_some()).count() < 4;
                    let b_is_edge =
                        nodes.get(b).unwrap().iter().filter(|i| i.is_some()).count() < 4;

                    match (a_is_edge, b_is_edge) {
                        (true, false) => std::cmp::Ordering::Less,
                        (false, true) => std::cmp::Ordering::Greater,
                        _ => std::cmp::Ordering::Equal,
                    }
                });

                for id in connections {
                    // Filter out any id's already in the grid
                    if grid.contains_id(id) {
                        continue;
                    }

                    // Insert the id into the grid - We can insert this without worrying about
                    // order, as we've sorted edges to come first in the connections.
                    //
                    // For the last node in the queue, we should already have inserted the ONLY
                    // other node it could be connected to
                    let x = start_x - placed;
                    let y = start_y + placed;
                    debug_assert!(
                        x >= 0 && y >= 0 && x <= max_axis && y <= max_axis,
                        "slot ({x},{y}) is off the grid at d={d}"
                    );
                    grid.insert(*id, Coordinate { x, y });
                    placed += 1;

                    // Also, insert the node into the queue, so we can process it's connections next
                    // loop
                    queue.push_front(id);
                }
            }
        }

        grid
    }

    pub fn insert(&mut self, id: usize, coord: Coordinate) {
        self.coord_to_id.insert(coord, id);
        self.id_to_coord.insert(id, coord);
    }

    pub fn contains_id(&self, id: &usize) -> bool {
        self.id_to_coord.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.id_to_coord.len()
    }

    pub fn get_coordinate(&self, id: &usize) -> Option<&Coordinate> {
        self.id_to_coord.get(id)
    }
}

#[derive(Debug)]
pub struct LightGrid(HashMap<usize, [Option<usize>; 4]>);

impl FromStr for LightGrid {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parsed_nodes = s.lines().map(|line| {
            let mut split = line.split('-');
            let id = split
                .next()
                .map(|i| i.parse::<usize>())
                .transpose()?
                .ok_or_else(|| Error::Parse(line.to_string()))?;

            let connections_split = split
                .next()
                .map(|connections| {
                    connections
                        .split(',')
                        .map(|n| n.parse::<usize>())
                        .collect::<Result<Vec<usize>, ParseIntError>>()
                })
                .transpose()?
                .ok_or_else(|| Error::Parse(line.to_string()))?;

            let connections = [
                connections_split.get(0).copied(),
                connections_split.get(1).copied(),
                connections_split.get(2).copied(),
                connections_split.get(3).copied(),
            ];

            Ok::<(usize, [Option<usize>; 4]), Error>((id, connections))
        });

        let mut nodes = HashMap::new();

        for parsed in parsed_nodes {
            let (node, connections) = parsed?;

            for connection in connections {
                if connection.is_none() {
                    continue;
                }

                // Insert the node with the connections if it doesn't exist.
                // If it already exists, make sure each missing connection is added.
                'add: {
                    let entry = nodes.entry(node).or_insert_with(|| connections);
                    if !entry.contains(&connection) {
                        let Some(next_available) = entry.iter().position(|n| n.is_none()) else {
                            // Already filled up - break the marker so we still continue onward to
                            // the node backlinks
                            break 'add;
                        };

                        entry[next_available] = connection;
                    }
                }

                // Insert the backwards link to the connected node
                nodes
                    .entry(connection.unwrap())
                    .and_modify(|entry| {
                        if entry.contains(&Some(node)) {
                            return;
                        }

                        let Some(next_available) = entry.iter().position(|n| n.is_none()) else {
                            // Already filled up
                            return;
                        };

                        entry[next_available] = Some(node);
                    })
                    .or_insert_with(|| [Some(node), None, None, None]);
            }
        }

        Ok(Self(nodes))
    }
}

impl LightGrid {
    pub fn find_middle_node(&self) -> usize {
        let nodes = &self.0;

        let corners = nodes
            .iter()
            .filter_map(|(id, connections)| {
                (connections.iter().filter(|o| o.is_some()).count() == 2).then_some(id)
            })
            .collect::<Vec<_>>();

        // A corner will ALWAYS have two edges connected to it, so we can safely grab the next element
        let corner = corners[0];
        let width = nodes.len().isqrt();

        let diagonal_to_middle = width / 2;

        let mut current = corner;
        let mut a = corner;
        let mut b = corner;

        for _ in 0..diagonal_to_middle {
            let last_a = a;
            let last_b = b;

            // This should always only return 2 edges at most!
            let mut connections = nodes.get(current).unwrap().iter().filter_map(|connection| {
                let Some(c) = connection else {
                    return None;
                };

                (c != last_a && c != last_b).then_some(c)
            });

            a = connections.next().unwrap();
            b = connections.next().unwrap();

            let a_connections = nodes.get(a).unwrap();
            let b_connections = nodes.get(b).unwrap();

            // Find common connection
            current = a_connections
                .iter()
                .find(|id| id.is_some_and(|i| i != *current) && b_connections.contains(*id))
                .map(|id| id.as_ref())
                .flatten()
                .unwrap();
        }

        return *current;
    }

    pub fn untangle_and_find_coordinate(
        &self,
        translations: [Coordinate; 3],
        target: usize,
    ) -> Coordinate {
        let nodes = &self.0;
        let grid = LookupGrid::new(nodes);

        let [id1_translation, id2_translation, id3_translation] = translations;

        let id1_coord = grid.get_coordinate(&1).unwrap();
        let id2_coord = grid.get_coordinate(&2).unwrap();
        let id3_coord = grid.get_coordinate(&3).unwrap();
        let target_coord = grid.get_coordinate(&target).unwrap();

        let offset = Coordinate {
            x: id1_translation.x - id1_coord.x,
            y: id1_translation.y - id1_coord.y,
        };

        let pivot = id1_translation;

        // Offset and apply rotations to all other points, while pivoting around ID 1
        let id2_rotations = Coordinate {
            x: id2_coord.x + offset.x,
            y: id2_coord.y + offset.y,
        }
        .apply_all_rotations(pivot);

        let id3_rotations = Coordinate {
            x: id3_coord.x + offset.x,
            y: id3_coord.y + offset.y,
        }
        .apply_all_rotations(pivot);

        let target_rotations = Coordinate {
            x: target_coord.x + offset.x,
            y: target_coord.y + offset.y,
        }
        .apply_all_rotations(pivot);

        for (method, id2) in id2_rotations.iter().enumerate() {
            // Check if id1 is aligned with it's point on this rotation
            if *id2 != id2_translation {
                continue;
            }

            // Check if id3 is aligned with it's point on this rotation
            let id3 = id3_rotations[method];

            if id3 != id3_translation {
                continue;
            }

            // We're aligned, get the rotated target coord and apply the offset to it.
            return target_rotations[method];
        }

        panic!("Didn't find a valid coordinate")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

    #[test]
    fn solution1() {
        let grid = LightGrid::from_str(INPUT1).unwrap();
        assert_eq!(grid.find_middle_node(), 6);
    }

    #[test]
    fn solution2() {
        let grid = LightGrid::from_str(INPUT1).unwrap();
        let coord = grid.untangle_and_find_coordinate(
            [
                Coordinate::new(11, 20),
                Coordinate::new(10, 22),
                Coordinate::new(12, 20),
            ],
            7,
        );
        assert_eq!(coord, Coordinate::new(12, 22))
    }
}
