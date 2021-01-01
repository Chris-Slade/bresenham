use point::Point;
use screen::Screen;

pub mod algorithm;
pub mod point;
pub mod screen;

pub trait Render {
    fn draw(&self, points: &Vec<Point>, screen: &mut Screen);
}

pub trait RenderLine {
    fn draw_line(&self, screen: &mut Screen, start: &Point, end: &Point);
}

impl<T> Render for T
where
    T: RenderLine,
{
    fn draw(&self, points: &Vec<Point>, screen: &mut Screen) {
        for line in points.chunks(2) {
            match line {
                [start, end] => self.draw_line(screen, start, end),
                _ => panic!("draw_lines called with invalid options"),
            }
        }
    }
}
