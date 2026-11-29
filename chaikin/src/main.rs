use macroquad::prelude::*;

mod chainkin;
mod drawing;
mod animation;
mod point;

use drawing::canvas::Canvas;

use crate::drawing::canvas::BACKGROUND;

#[macroquad::main("Chaikin")]
async fn main() {
    let mut canvas=Canvas::new();

    loop{
        clear_background(BACKGROUND);
        canvas.handle_input();
        canvas.update(get_frame_time());
        canvas.draw();
        next_frame().await;
    }
}
