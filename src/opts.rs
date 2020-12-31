use crate::point::Point;
use anyhow::{anyhow, ensure, Result};
use std::convert::TryFrom;

#[derive(PartialEq, Debug)]
pub struct Opts {
    pub dimensions: Point,
    pub points: Vec<Point>,
    pub algorithm: Algorithm,
}

#[derive(PartialEq, Debug)]
pub enum Algorithm {
    Bresenham,
    XiaolinWu,
    Midpoint,
}

impl Algorithm {
    fn get_type(self: &Self) -> AlgorithmType {
        match self {
            Algorithm::Bresenham | Algorithm::XiaolinWu => AlgorithmType::Line,
            Algorithm::Midpoint => AlgorithmType::Circle,
        }
    }
}

#[derive(PartialEq, Debug)]
pub enum AlgorithmType {
    Line,
    Circle,
}

pub fn getopts(args: &mut Vec<String>) -> Result<Opts> {
    ensure!(args.len() > 0, "Insufficient arguments");
    args.remove(0); // Get rid of the executable

    let algorithm = get_algorithm(args)?.unwrap_or(Algorithm::Bresenham);

    // Line algorithms need dimension + at least two points, circle only needs
    // one point
    ensure!(
        args.len()
            >= match algorithm.get_type() {
                AlgorithmType::Line => 3,
                AlgorithmType::Circle => 2,
            },
        "Insufficient arguments"
    );

    let dimensions = Point::try_from(args[0].as_str())?;

    ensure!(
        dimensions.x <= 1000 || dimensions.y <= 1000,
        "Dimensions too large"
    );

    ensure!(dimensions.x > 0 || dimensions.y > 0, "Dimensions too small");

    let points = parse_points(&args[1..])?;

    if algorithm.get_type() == AlgorithmType::Line {
        ensure!(points.len() % 2 != 1, "Odd number of points specified");
    }

    for point in &*points {
        ensure!(
            point.x >= 0 || point.x < dimensions.x || point.y >= 0 || point.y < dimensions.y,
            "Point is out of bounds: {}",
            point
        );
    }

    return Ok(Opts {
        algorithm,
        dimensions,
        points,
    });
}

fn get_algorithm(args: &mut Vec<String>) -> Result<Option<Algorithm>> {
    // Find the argument index
    let index = args
        .iter()
        .position(|arg| arg == "--algorithm" || arg == "-a");
    match index {
        Some(index) => {
            if index + 1 >= args.len() {
                Err(anyhow!("{} requires a value", args[index]))
            } else {
                args.remove(index); // Remove the --algorithm
                let value = args.remove(index); // Get the value
                match value.as_str() {
                    "bresenham" => Ok(Some(Algorithm::Bresenham)),
                    "xiaolinwu" => Ok(Some(Algorithm::XiaolinWu)),
                    "circle" | "midpointcircle" | "midpoint" => Ok(Some(Algorithm::Midpoint)),
                    _ => Err(anyhow!("Invalid algorithm: {}", value)),
                }
            }
        }
        None => Ok(None),
    }
}

fn parse_points(points: &[String]) -> Result<Vec<Point>> {
    points
        .iter()
        .map(|line| Point::try_from(line.as_str()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_getopt() {
        let mut args = vec![
            "./bresenham".to_owned(),
            "25x25".to_owned(),
            "1x1".to_owned(),
            "2x2".to_owned(),
            "--algorithm".to_owned(),
            "bresenham".to_owned(),
        ];
        assert_eq!(
            getopts(&mut args).unwrap(),
            Opts {
                dimensions: Point::new(25, 25),
                points: vec![Point::new(1, 1), Point::new(2, 2)],
                algorithm: Algorithm::Bresenham,
            }
        );
    }
}
