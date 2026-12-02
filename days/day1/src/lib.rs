use std::{collections::HashMap, num::ParseIntError, str::FromStr};

use derive_more::{Deref, Display, Error};

#[derive(Debug, Display, Error)]
pub enum Error {
    ParseId(ParseIntError),
}

#[derive(Debug, Deref, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
pub struct Id(i32);

impl FromStr for Id {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map_err(Error::ParseId).map(Self)
    }
}

pub struct InventoryList(Vec<(Id, i32)>);

impl FromStr for InventoryList {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let ids = s.split_ascii_whitespace().map(Id::from_str);

        // Make a map for temporary counting
        //
        // We give it a good amount of capacity as it takes up virtually no space, and it
        // is temporary
        let mut map = HashMap::with_capacity(1000);

        for result in ids {
            let id = result?;
            map.entry(id).and_modify(|count| *count += 1).or_insert(1);
        }

        let mut vec: Vec<(Id, i32)> = map.iter().map(|(i, c)| (*i, *c)).collect();
        vec.sort_by(|(_, a), (_, b)| b.cmp(a));

        Ok(Self(vec))
    }
}

impl InventoryList {
    pub fn multiply_most_common(&self) -> i32 {
        *self.0[0].0 * *self.0[1].0 * *self.0[2].0
    }

    pub fn multiply_least_common(&self) -> i32 {
        self.0
            .iter()
            .rev()
            .take(3)
            .fold(1, |acc, (id, _)| acc * **id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

    #[test]
    fn parse() {
        InventoryList::from_str(INPUT1).unwrap();
    }

    #[test]
    fn solution1() {
        let list = InventoryList::from_str(INPUT1).unwrap();
        assert!(list.multiply_most_common() == 186276)
    }

    #[test]
    fn solution2() {
        let list = InventoryList::from_str(INPUT1).unwrap();
        assert!(list.multiply_least_common() == 193050)
    }
}
