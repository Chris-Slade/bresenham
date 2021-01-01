use crate::render::{point::Point, screen::Screen, Render};
use std::mem;

pub struct XiaolinWu {}

impl Render for XiaolinWu {
    fn draw(&self, points: &Vec<Point>, screen: &mut Screen) {
        // TODO Abstract?
        for line in points.chunks(2) {
            match line {
                [start, end] => draw_line(screen, start, end),
                _ => panic!("draw_lines called with invalid options"),
            }
        }
    }
}

fn ifract(x: f64) -> f64 {
    1.0 - x.fract()
}

fn draw_line(screen: &mut Screen, start: &Point, end: &Point) {
    let mut x1 = start.x as f64;
    let mut y1 = start.y as f64;
    let mut x2 = end.x as f64;
    let mut y2 = end.y as f64;
    let (mut dx, mut dy) = (x2 - x1, y2 - y1);
    let steep = dx < dy;
    let p = |x: f64, y: f64| {
        if steep {
            Point::new(y, x)
        } else {
            Point::new(x, y)
        }
    };
    let mut draw = |p: Point, val: f64| {
        screen.set(p.x as usize, p.y as usize, val);
    };

    if steep {
        mem::swap(&mut x1, &mut y1);
        mem::swap(&mut x2, &mut y2);
        mem::swap(&mut dx, &mut dy);
    }
    if x2 < x1 {
        mem::swap(&mut x1, &mut x2);
        mem::swap(&mut y1, &mut y2);
    }

    let gradient = dy / dx;
    let mut intery = y1 + ifract(x1) * gradient;
    let mut draw_endpoint = |point: Point| {
        let xend = point.x.round();
        let yend = point.y + gradient * (xend - point.x);
        let xgap = ifract(point.x + 0.5);
        let (px, py) = (xend.trunc(), yend.trunc());
        draw(p(px, py), ifract(yend) * xgap);
        draw(p(px, py + 1.0), yend.fract() * xgap);
        return px as usize;
    };

    let xstart = draw_endpoint(p(start.x, start.y)) + 1;
    let xend = draw_endpoint(p(end.x, end.y));

    for x in xstart..xend {
        let y = intery.trunc();
        draw(p(x as f64, y), ifract(intery));
        draw(p(x as f64, y + 1.0), intery.fract());
        intery += gradient;
    }
}
