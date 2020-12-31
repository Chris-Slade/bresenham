use anyhow::{anyhow, Context, Result};
use std::convert::TryFrom;
use std::fmt;

#[derive(Debug, Copy, Clone)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    #[allow(unused)]
    pub fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }
}

impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

impl TryFrom<&str> for Point {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut split = value.split("x");
        let x =
            parse(split.next()).with_context(|| format!("Unable to parse x in \"{}\"", value))?;
        let y =
            parse(split.next()).with_context(|| format!("Unable to parse y in \"{}\"", value))?;
        Ok(Point { x, y })
    }
}

fn parse(value: Option<&str>) -> Result<i32> {
    Ok(value
        .ok_or(anyhow!("Unable to parse point coordinate"))?
        .parse::<i32>()?)
}

impl fmt::Display for Point {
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
        assert_eq!(Point { x: 1, y: 1 }, Point { x: 1, y: 1 });
    }

    #[test]
    fn coord_try_from() {
        assert_eq!(Point { x: 10, y: 20 }, Point::try_from("10x20").unwrap());
    }

    #[test]
    fn coord_display() {
        assert_eq!("(25, 50)", format!("{}", Point { x: 25, y: 50 }))
    }
}
