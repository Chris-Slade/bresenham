use crate::render::{point::Point, screen::Screen, Render};

pub struct Bresenham {}

impl Render for Bresenham {
    fn draw(&self, points: &Vec<Point>, screen: &mut Screen) {
        for line in points.chunks(2) {
            match line {
                [start, end] => draw_line(screen, start, end),
                _ => panic!("draw_lines called with invalid options"),
            }
        }
    }
}

fn draw_line(screen: &mut Screen, start: &Point, end: &Point) {
    let mut point = *start; // Copy so we can mutate
    let dx = (end.x - point.x).abs();
    let sx = if point.x < end.x { 1.0 } else { -1.0 };
    let dy = -(end.y - point.y).abs();
    let sy = if point.y < end.y { 1.0 } else { -1.0 };
    let mut err = dx + dy;
    loop {
        screen.setf(point.x, point.y, 1.0);
        if point.x == end.x && point.y == end.y {
            return;
        }
        let e2 = 2.0 * err;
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
