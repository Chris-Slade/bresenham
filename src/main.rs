use crate::opts::{getopts, Algorithm};
use crate::screen::Screen;
use anyhow::{Context, Result};
use std::{convert::TryFrom, env};

mod bresenham;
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

    match opts.algorithm {
        Algorithm::Bresenham => bresenham::draw_lines(&opts.points, &mut screen),
        _ => panic!(),
    }

    println!("{}", screen);

    Ok(())
}
