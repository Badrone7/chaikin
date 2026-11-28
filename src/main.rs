use chaikin::animation::{Animation, STEPS};
use chaikin::chaikin::Point;
use macroquad::prelude::*;

const POINT_RADIUS: f32 = 6.0;
const LINE_WIDTH: f32 = 2.0;
const FONT_SIZE: f32 = 22.0;

#[derive(Default)]
struct App {
    control: Vec<Point>,
    animation: Option<Animation>,
    /// Enter was accepted; stays true while points are being added.
    running: bool,
    warn_empty: bool,
}

impl App {
    fn add_point(&mut self, p: Point) {
        self.control.push(p);
        self.warn_empty = false;
        if self.running {
            self.animation = Animation::new(&self.control);
        }
    }

    fn start(&mut self) {
        if self.control.is_empty() {
            self.warn_empty = true;
            return;
        }
        // Pressing Enter again must not rewind a running animation.
        if !self.running {
            self.running = true;
            self.animation = Animation::new(&self.control);
        }
    }

    fn clear(&mut self) {
        *self = Self::default();
    }

    fn status(&self) -> String {
        if self.warn_empty {
            return "Draw at least one point before pressing Enter".into();
        }
        if !self.running {
            return "Left click: add point | Enter: start | C: clear | Esc: quit".into();
        }
        match &self.animation {
            None => "One point: add more to draw a curve | C: clear | Esc: quit".into(),
            Some(a) if !a.is_cycling() => "Two points: straight line | C: clear | Esc: quit".into(),
            Some(a) => format!("Step {} / {STEPS} | C: clear | Esc: quit", a.step()),
        }
    }

    fn draw(&self) {
        clear_background(BLACK);

        if let Some(animation) = &self.animation {
            for s in animation.curve().windows(2) {
                draw_line(s[0].x, s[0].y, s[1].x, s[1].y, LINE_WIDTH, GREEN);
            }
        }

        for p in &self.control {
            draw_circle(p.x, p.y, 2.0, WHITE);
            draw_circle_lines(p.x, p.y, POINT_RADIUS, 1.5, WHITE);
        }

        let color = if self.warn_empty { YELLOW } else { LIGHTGRAY };
        draw_text(self.status(), 12.0, 24.0, FONT_SIZE, color);
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Chaikin".to_owned(),
        window_width: 1000,
        window_height: 700,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::default();

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let (x, y) = mouse_position();
            app.add_point(Point::new(x, y));
        }
        if is_key_pressed(KeyCode::C) {
            app.clear();
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            app.start();
        }
        if let Some(animation) = &mut app.animation {
            animation.update(get_frame_time());
        }

        app.draw();
        next_frame().await;
    }
}
