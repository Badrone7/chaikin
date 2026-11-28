use std::io::SeekFrom::Current;

use macroquad::{color::{BLUE, PINK}, input::{KeyCode::Enter, MouseButton, is_key_pressed, is_mouse_button_pressed, mouse_position}, shapes::{draw_circle, draw_line}};
use crate::chainkin::algorithm::iterate_points;
use crate::point::Point;

pub struct Canvas{
    points:Vec<Point>,
    current_points:Vec<Point>,
}

impl Canvas {
    pub fn new() -> Self {
        Self { 
            points: Vec::new(),
            current_points:Vec::new(), 
        }
    }

    pub fn handle_input(&mut self) {
        if is_mouse_button_pressed(MouseButton::Left){
            let (x,y)= mouse_position();

            let point=Point::new(x as f64, y as f64);
            self.points.push(point);
        }

        if is_key_pressed(Enter) && self.points.len()>=2{
            let source = if  self.current_points.is_empty() {
                &self.points
            } else {
                &self.current_points
            };

            self.current_points=iterate_points(source);
        }
    }


    pub fn draw(&self) {
        for point in &self.points{
            draw_circle(point.x as f32, point.y as f32, 5.0, PINK);
        }

        let curve = if self.current_points.is_empty() {
            &self.points
        } else {
            &self.current_points
        };

        for pair in curve.windows(2){
            let current= &pair[0];
            let next =&pair[1];

            draw_line(current.x as f32, current.y as f32, next.x as f32, next.y as f32 , 2.0, BLUE);
        }
    }
}