use crate::render::Render;
use bresenham::Bresenham;
use xiaolinwu::XiaolinWu;

pub mod bresenham;
pub mod xiaolinwu;

#[derive(PartialEq, Debug)]
pub enum Algorithm {
    Bresenham,
    XiaolinWu,
    Midpoint,
}

impl Algorithm {
    pub fn get_type(self: &Self) -> AlgorithmType {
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

pub fn get_renderer(algorithm: Algorithm) -> Box<dyn Render> {
    match algorithm {
        Algorithm::Bresenham => Box::new(Bresenham {}),
        Algorithm::XiaolinWu => Box::new(XiaolinWu {}),
        Algorithm::Midpoint => unimplemented!(), // TODO
    }
}
