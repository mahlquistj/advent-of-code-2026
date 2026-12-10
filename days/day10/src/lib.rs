use derive_more::{Display, Error};

#[derive(Debug, Display, Error)]
pub enum Error {
    Parse(#[error(ignore)] String),
}

pub enum Tile {
    Path,
    Crystal,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {}
}
