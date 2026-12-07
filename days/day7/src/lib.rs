use std::{
    collections::HashMap,
    num::ParseIntError,
    ops::{Add, Div, Mul, Sub},
    str::FromStr,
};

use derive_more::{Display, Error, From};

// I had to give up on pt2 and use the z3 crate for the solver. I'm not writing a solver myself
// today 🙃
use z3::ast::Real;
use z3::{SatResult, Solver};

type ID = String;

#[derive(Debug, Display, Error, From)]
pub enum Error {
    #[from(skip)]
    Parse(#[error(ignore)] String),
    #[from(skip)]
    ParseOffsetInt(#[error(ignore)] String),
    ParseInt(ParseIntError),
}

#[derive(Debug, Display, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
#[display("{x},{y}")]
pub struct Vec2 {
    x: i64,
    y: i64,
}

impl Vec2 {
    pub fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: (self.x + rhs.x),
            y: (self.y + rhs.y),
        }
    }
}

impl Sub for Vec2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: (self.x - rhs.x),
            y: (self.y - rhs.y),
        }
    }
}

impl<T: Copy> Div<T> for Vec2
where
    i64: Div<T, Output = i64>,
{
    type Output = Self;

    fn div(self, rhs: T) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl<T: Copy> Mul<T> for Vec2
where
    i64: Mul<T, Output = i64>,
{
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

#[derive(Debug, Clone, Display)]
pub enum LocationInstruction {
    #[display("is at {_0}")]
    IsAt(Vec2),
    #[display("is {offset} from {from}")]
    OffsetBy { from: ID, offset: Vec2 },
    #[display("is between {_0} and {_1}")]
    Between(ID, ID),
}

impl FromStr for LocationInstruction {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut split = s.split_ascii_whitespace();

        // Make sure the first token is equal to "is", and then grab the next, so we can determine
        // what type of instruction we're dealing with.
        let next = split
            .next()
            .is_some_and(|s| s == "is")
            .then(|| split.next())
            .flatten()
            .ok_or_else(|| Error::Parse(s.to_string()))?;

        match next {
            "at" => {
                let coordinate = split
                    .next()
                    .and_then(|c| {
                        let mut coord_split = c.split(',');
                        coord_split.next().zip(coord_split.next())
                    })
                    .ok_or_else(|| Error::Parse(s.to_string()))?;

                let position = Vec2 {
                    x: coordinate.0.parse()?,
                    y: coordinate.1.parse()?,
                };

                return Ok(Self::IsAt(position));
            }
            "between" => {
                let mut parts = split.filter_map(|s| (s != "and").then_some(s));

                let (a, b) = parts
                    .next()
                    .zip(parts.next())
                    .ok_or_else(|| Error::Parse(s.to_string()))?;

                return Ok(Self::Between(a.to_string(), b.to_string()));
            }
            // The rest has to be the offset instruction - if not, we have invalid input
            offset => {
                let id = split
                    .filter_map(|s| (s != "from").then_some(s))
                    .next()
                    .ok_or_else(|| Error::Parse(s.to_string()))?;

                let mut offsets = offset.split(',');
                let x_parsed = offsets.next().map(str::parse).transpose()?;
                let y_parsed = offsets.next().map(str::parse).transpose()?;
                let (x, y) = x_parsed
                    .zip(y_parsed)
                    .ok_or_else(|| Error::Parse(s.to_string()))?;

                Ok(Self::OffsetBy {
                    from: id.to_string(),
                    offset: Vec2 { x, y },
                })
            }
        }
    }
}

#[derive(Debug)]
pub struct InstructionMap(HashMap<ID, Vec<LocationInstruction>>);

impl FromStr for InstructionMap {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map = HashMap::new();

        s.lines()
            .map(|line| {
                let mut split = line.split_ascii_whitespace();
                let id = split
                    .next()
                    .ok_or_else(|| Error::Parse(line.to_string()))?
                    .to_string();
                let instruction = LocationInstruction::from_str(
                    &split.collect::<Vec<_>>().join(" ").to_string(),
                )?;
                Result::<(ID, LocationInstruction), Error>::Ok((id, instruction))
            })
            .try_for_each(|res| {
                let (id, instruction) = match res {
                    Ok(ok) => ok,
                    Err(e) => return Err(e),
                };

                map.entry(id)
                    .and_modify(|instructions: &mut Vec<LocationInstruction>| {
                        instructions.push(instruction.clone())
                    })
                    .or_insert_with(|| vec![instruction]);

                Ok(())
            })?;

        Ok(Self(map))
    }
}

impl InstructionMap {
    // Finds the position of the given ID *IF* the id is able to be found by only traversing single
    // instructions. If not, it will panic.
    pub fn find_position_of_deterministic(&self, id: &str) -> Vec2 {
        let id = id.to_string();
        self.traverse_singular(&id).expect("Didn't find position")
    }

    fn traverse_singular(&self, id: &ID) -> Option<Vec2> {
        let Some(instructions) = self.0.get(id) else {
            println!("Failed to look-up instruction for id {id}");
            return None;
        };

        match &instructions[0] {
            LocationInstruction::OffsetBy { from, offset } => {
                let position = self.traverse_singular(from)?;

                let offset_position = position + *offset;

                Some(offset_position)
            }
            LocationInstruction::Between(a, b) => {
                let a_position = self.traverse_singular(a)?;
                let b_position = self.traverse_singular(b)?;

                let between = (a_position + b_position) / 2;

                Some(between)
            }
            LocationInstruction::IsAt(position) => Some(*position),
        }
    }

    pub fn find_position_of_z3(&self, id: &str) -> Vec2 {
        let solver = Solver::new();
        let mut vars = HashMap::new();

        const AXES: [&str; 2] = ["x", "y"];

        // Simple function to create vars for z3 lazily
        let mut var = |name: String| -> Real {
            vars.entry(name.to_string())
                .or_insert_with(|| Real::new_const(name))
                .clone()
        };

        // fn var(vars: &mut HashMap<String, Real>, name: String) -> Real {
        //     vars.entry(name.to_string())
        //         .or_insert_with(|| Real::new_const(name))
        //         .clone()
        // }

        // Translate instructions into z3 AST
        for (lid, instructions) in &self.0 {
            for instruction in instructions {
                match instruction {
                    // Lx = Vx, Ly = Vy
                    LocationInstruction::IsAt(pos) => {
                        for (axis, val) in AXES.iter().zip([pos.x, pos.y]) {
                            let l = var(format!("{lid}{axis}"));
                            solver.assert(l.safe_eq(&Real::from_rational(val, 1)).unwrap())
                        }
                    }
                    // 2 * L = A + B
                    LocationInstruction::Between(a, b) => {
                        for axis in AXES {
                            let l = var(format!("{lid}{axis}"));
                            let av = var(format!("{a}{axis}"));
                            let bv = var(format!("{b}{axis}"));
                            solver.assert((l.clone() + l).safe_eq(&(av + bv)).unwrap());
                        }
                    }
                    // Lx - Fx = Ox, Ly - Fy = Oy
                    LocationInstruction::OffsetBy { from, offset } => {
                        for (axis, val) in AXES.iter().zip([offset.x, offset.y]) {
                            let l = var(format!("{lid}{axis}"));
                            let o = var(format!("{from}{axis}"));
                            solver.assert((l - o).safe_eq(&Real::from_rational(val, 1)).unwrap())
                        }
                    }
                }
            }
        }

        assert_eq!(
            solver.check(),
            SatResult::Sat,
            "z3 couldn't satisfy the equation."
        );

        let model = solver.get_model().unwrap();

        let read = |name: &str| -> i64 {
            let val = model.eval(&vars[name], true).unwrap();
            let (num, den) = val.as_rational().unwrap();
            assert_eq!(den, 1, "expected integer for {name}");
            num
        };

        Vec2::new(read(&format!("{id}x")), read(&format!("{id}y")))
    }

    // This was my second attempt at pt2 before giving up, and asking the internet.
    // I did not figure out the approach, and also conceded to pull in z3 as the solver.
    //
    // Finds the position of the given ID - If it's not able to find it, it will panic.
    #[allow(unused)]
    fn find_position_of(&self, id: &str) -> Vec2 {
        let mut cache = HashMap::new();
        let id = id.to_string();

        let mut runs = 0;
        let mut last = 0;
        loop {
            runs += 1;
            self.try_resolve_positions(&mut cache);
            let progressed = last < cache.len();
            last = cache.len();
            println!("Run {}: {}/{} resolved", runs, cache.len(), self.0.len());
            if !progressed {
                break;
            }
        }

        *cache.get(&id).expect("Failed to find id")
    }

    fn try_resolve_positions<'a>(&'a self, cache: &mut HashMap<ID, Vec2>) {
        for (lid, instructions) in &self.0 {
            let lid_position = cache.get(lid).copied();

            for instruction in instructions {
                match instruction {
                    LocationInstruction::OffsetBy { from, offset } => {
                        let position = cache.get(from);

                        match (lid_position, position) {
                            (Some(pos), None) => {
                                let offset = pos - *offset;
                                cache.insert(from.to_string(), offset);
                            }
                            (None, Some(pos)) => {
                                let offset = *pos + *offset;
                                cache.insert(lid.to_string(), offset);
                            }
                            // Either both are known (which the cache should've returned a position
                            // for) or both are unknown, in which case we can't do anything about it.
                            _ => (),
                        }
                    }

                    LocationInstruction::Between(a, b) => {
                        let a_position = cache.get(a);
                        let b_position = cache.get(b);

                        match (lid_position, a_position, b_position) {
                            (Some(lid_pos), Some(a_pos), None) => {
                                let direction = *a_pos - lid_pos;
                                let position = lid_pos + direction;

                                cache.insert(b.to_string(), position);
                            }
                            (Some(lid_pos), None, Some(b_pos)) => {
                                let direction = *b_pos - lid_pos;
                                let position = lid_pos + direction;

                                cache.insert(a.to_string(), position);
                            }
                            (None, Some(&a_pos), Some(&b_pos)) => {
                                let between = (a_pos + b_pos) / 2;
                                cache.insert(lid.to_string(), between);
                            }
                            _ => (), // We can't
                        }
                    }

                    // If we get an `IsAt` variant, we know that only LID could've matched, so we
                    // just return the position
                    LocationInstruction::IsAt(position) => {
                        if lid_position.is_none() {
                            cache.insert(lid.to_string(), *position);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;

    #[test]
    fn solution1() {
        let map = InstructionMap::from_str(INPUT1).unwrap();
        assert_eq!(
            map.find_position_of_deterministic("SHOVEL"),
            Vec2::new(10185, 13797)
        )
    }

    // No test cases for solution 2 - Crossed fingers my implementation just works 🙃
}
