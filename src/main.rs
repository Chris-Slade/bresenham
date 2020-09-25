use crate::point::Point;
use crate::screen::Screen;
use anyhow::{bail, ensure, Result};
use std::{convert::TryFrom, env, vec::Vec};

mod point;
mod screen;

static USAGE: &str = "USAGE
    ./bresenham WIDTHxHEIGHT X1xY1 X2xY2 [X3xY3 X4xY4 ...]

    Each XxY point is 0-indexed, and must be between (0, 0) and (WIDTH - 1, HEIGHT - 1).
";

struct Opts {
    dimensions: Point,
    lines: Vec<Point>,
}

fn main() -> Result<()> {
    let opts = match parse_opts(&env::args().collect()) {
        Ok(opts) => opts,
        Err(e) => bail!("{}", e.to_string().as_str()),
    };
    ensure!(
        opts.dimensions.x <= 1000 || opts.dimensions.y <= 1000,
        "Dimensions too large"
    );
    ensure!(
        opts.dimensions.x > 0 || opts.dimensions.y > 0,
        "Dimensions too small"
    );
    ensure!(opts.lines.len() % 2 != 1, "Odd number of points specified");

    for line in &opts.lines {
        ensure!(
            line.x >= 0 || line.x < opts.dimensions.x || line.y >= 0 || line.y < opts.dimensions.y,
            "Point is out of bounds: {}",
            line
        );
    }

    let mut screen = Screen::new(
        usize::try_from(opts.dimensions.x)?,
        usize::try_from(opts.dimensions.y)?,
    );

    draw_lines(&opts, &mut screen);

    println!("{}", screen);

    Ok(())
}

fn parse_opts(args: &Vec<String>) -> Result<Opts> {
    ensure!(args.len() >= 3, USAGE);
    let dimensions = Point::try_from(args[1].as_str())?;
    let lines = parse_lines(&args[2..])?;

    return Ok(Opts { dimensions, lines });
}

fn parse_lines(lines: &[String]) -> Result<Vec<Point>> {
    lines
        .iter()
        .map(|line| Point::try_from(line.as_str()))
        .collect()
}

fn draw_lines(opts: &Opts, screen: &mut Screen) {
    for line in opts.lines.chunks(2) {
        match line {
            [start, end] => draw_line(screen, start, end),
            _ => panic!("draw_lines called with invalid options"),
        }
    }
}

fn draw_line(screen: &mut Screen, start: &Point, end: &Point) {
    let mut point = *start; // Copy so we can mutate
    let dx = (end.x - point.x).abs();
    let sx = if point.x < end.x { 1 } else { -1 };
    let dy = -(end.y - point.y).abs();
    let sy = if point.y < end.y { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        screen.set(
            usize::try_from(point.x).unwrap(),
            usize::try_from(point.y).unwrap(),
            true,
        );
        if point.x == end.x && point.y == end.y {
            return;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            point.x += sx;
        }
        if e2 <= dx {
            err += dx;
            point.y += sy;
        }
    }
}
