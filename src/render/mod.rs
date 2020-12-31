use point::Point;
use screen::Screen;

pub mod algorithm;
pub mod point;
pub mod screen;

pub trait Render {
    fn draw(&self, points: &Vec<Point>, screen: &mut Screen);
}
