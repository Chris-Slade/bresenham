use anyhow::anyhow;
use std::convert::TryFrom;
use std::fmt;

#[derive(Debug, Copy, Clone)]
pub struct Coord {
    pub x: i32,
    pub y: i32,
}

impl PartialEq for Coord {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

impl TryFrom<&str> for Coord {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut split = value.split("x");
        let x = split
            .next()
            .ok_or(anyhow!("Missing x value: \"{}\"", value))?
            .parse::<i32>()?;
        let y = split
            .next()
            .ok_or(anyhow!("Missing y value: \"{}\"", value))?
            .parse::<i32>()?;
        Ok(Coord { x, y })
    }
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coord_partial_eq() {
        assert_eq!(Coord { x: 1, y: 1 }, Coord { x: 1, y: 1 });
    }

    #[test]
    fn coord_try_from() {
        assert_eq!(Coord { x: 10, y: 20 }, Coord::try_from("10x20").unwrap());
    }

    #[test]
    fn coord_display() {
        assert_eq!("(25, 50)", format!("{}", Coord { x: 25, y: 50 }))
    }
}
