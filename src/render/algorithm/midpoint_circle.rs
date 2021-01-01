use crate::render::screen::Screen;
use glam::Vec3;

pub fn draw_circle(screen: &mut Screen, circle: Vec3) {
    // TODO
    // f = 1 - radius
    // ddf_x = 1
    // ddf_y = -2 * radius
    // x = 0
    // y = radius
    // self.set(x0, y0 + radius, colour)
    // self.set(x0, y0 - radius, colour)
    // self.set(x0 + radius, y0, colour)
    // self.set(x0 - radius, y0, colour)
    //
    // while x < y:
    //     if f >= 0:
    //         y -= 1
    //         ddf_y += 2
    //         f += ddf_y
    //     x += 1
    //     ddf_x += 2
    //     f += ddf_x
    //     self.set(x0 + x, y0 + y, colour)
    //     self.set(x0 - x, y0 + y, colour)
    //     self.set(x0 + x, y0 - y, colour)
    //     self.set(x0 - x, y0 - y, colour)
    //     self.set(x0 + y, y0 + x, colour)
    //     self.set(x0 - y, y0 + x, colour)
    //     self.set(x0 + y, y0 - x, colour)
    //     self.set(x0 - y, y0 - x, colour)
}
