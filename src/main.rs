use crate::opts::{getopts, Opts};
use crate::point::Point;
use crate::screen::Screen;
use anyhow::{Context, Result};
use std::{convert::TryFrom, env};

mod opts;
mod point;
mod screen;

static USAGE: &str = "USAGE
    ./bresenham [--algorithm=bresenham|xiaolinwu] WIDTHxHEIGHT X1xY1 X2xY2 [X3xY3 X4xY4 ...]

    ./bresenham --algorithm=circle WIDTHxHEIGHT X1xY1 [X2xY2 ...]

    Draw a line or circle using the given points and algorithm.

    If no algorithm is provided, it defaults to Bresenham.

    Each XxY point is 0-indexed, and must be between (0, 0) and (WIDTH - 1, HEIGHT - 1).
";

fn main() -> Result<()> {
    let mut args = env::args().collect::<Vec<String>>();
    let opts = getopts(&mut args).context(USAGE)?;

    let mut screen = Screen::new(
        usize::try_from(opts.dimensions.x)?,
        usize::try_from(opts.dimensions.y)?,
    );

    draw_lines(&opts, &mut screen);

    println!("{}", screen);

    Ok(())
}

fn draw_lines(opts: &Opts, screen: &mut Screen) {
    for line in opts.points.chunks(2) {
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
