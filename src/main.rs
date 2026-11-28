use chaikin::animation::Animation;
use chaikin::chaikin::Point;
use macroquad::prelude::*;

const POINT_RADIUS: f32 = 6.0;
const LINE_WIDTH: f32 = 2.0;

fn draw(control: &[Point], animation: Option<&Animation>) {
    clear_background(BLACK);

    if let Some(animation) = animation {
        for s in animation.curve().windows(2) {
            draw_line(s[0].x, s[0].y, s[1].x, s[1].y, LINE_WIDTH, GREEN);
        }
    }

    for p in control {
        draw_circle(p.x, p.y, 2.0, WHITE);
        draw_circle_lines(p.x, p.y, POINT_RADIUS, 1.5, WHITE);
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Chaikin".to_owned(),
        window_width: 1000,
        window_height: 700,
        window_resizable: false,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut control = Vec::new();
    let mut animation: Option<Animation> = None;

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        match &mut animation {
            // No new points once a line is being drawn.
            Some(animation) => animation.update(get_frame_time()),
            None => {
                if is_mouse_button_pressed(MouseButton::Left) {
                    let (x, y) = mouse_position();
                    control.push(Point::new(x, y));
                }
                // Stays `None` with fewer than 2 points.
                if is_key_pressed(KeyCode::Enter) {
                    animation = Animation::new(&control);
                }
            }
        }

        draw(&control, animation.as_ref());
        next_frame().await;
    }
}
