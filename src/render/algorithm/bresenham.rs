use crate::render::{point::Point, screen::Screen, RenderLine};

pub struct Bresenham {}

impl RenderLine for Bresenham {
    fn draw_line(&self, screen: &mut Screen, start: &Point, end: &Point) {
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
}
