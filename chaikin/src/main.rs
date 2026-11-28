use macroquad::prelude::*;

mod chainkin;
mod drawing;
mod animation;
mod point;

use drawing::canvas::Canvas;

#[macroquad::main("Chaikin")]
async fn main() {
    let mut canvas=Canvas::new();

    loop{
        clear_background(BLACK);
        canvas.handle_input();
        canvas.draw();
        next_frame().await;
    }
}
