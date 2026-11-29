
use macroquad::{color::{ Color}, input::{KeyCode::{C, Enter, Escape}, MouseButton, is_key_pressed, is_mouse_button_pressed, mouse_position}, miniquad::window::quit, shapes::{draw_circle, draw_circle_lines, draw_line, draw_rectangle}, text::draw_text, window::{screen_height, screen_width}};
use crate::chainkin::algorithm::iterate_points;
use crate::point::Point;

const PANEL_WIDTH:f32=240.0;
const MIN_DISTANCE:f64=15.0;

//COLORS 💕
pub const BACKGROUND: Color = Color::from_rgba(23, 24, 39, 255);
const PANEL: Color = Color::from_rgba(252, 234, 242, 255);
const TEXT_COLOR: Color = Color::from_rgba(84, 33, 60, 255);
const ACCENT: Color = Color::from_rgba(193, 61, 120, 255);
const CURVE_COLOR: Color = Color::from_rgba(167, 139, 250, 255);
const POINT_COLOR: Color = Color::from_rgba(240, 90, 157, 255);

#[derive(Debug,Clone,Copy,PartialEq)]
enum AnimationState {
    Idle,
    ShowingOriginal,
    Iterating,
    ShowingFinal,
}
pub struct Canvas{
    points:Vec<Point>,
    current_points:Vec<Point>,
    // is_animating:bool,
    state:AnimationState,
    elapsed:f32,
    iteration:usize,
}

impl Canvas {
    pub fn new() -> Self {
        Self { 
            points: Vec::new(),
            current_points:Vec::new(), 
            // is_animating:false,
            state:AnimationState::Idle,
            elapsed:0.0,
            iteration:0,
        }
    }

    pub fn handle_input(&mut self) {
        if is_mouse_button_pressed(MouseButton::Left){
            if self.state!=AnimationState::Idle{
                return;
            }
            let (x,y)= mouse_position();

            if x>=screen_width()-PANEL_WIDTH {
                return;
            }

            let adjacent=self.points.iter().any(|p| {
                let dx = p.x-x as f64;
                let dy = p.y-y as f64;

                dx*dx+dy*dy < MIN_DISTANCE * MIN_DISTANCE
            });

            if !adjacent {
                let point=Point::new(x as f64, y as f64);
                self.points.push(point);
            }

        }

        if is_key_pressed(Enter) && self.points.len()>=2{
            self.current_points=self.points.clone();
            
            
            // self.is_animating=true;
            self.state=AnimationState::ShowingOriginal;
            self.elapsed=0.0;
            self.iteration=0;
        }

        if is_key_pressed(C) {
            self.current_points.clear();
            self.points.clear();

            self.state=AnimationState::Idle;
            self.elapsed=0.0;
            self.iteration=0;
        }

        if is_key_pressed(Escape){
            quit();
        }

    }

    pub fn update(&mut self,delta_time:f32){

        self.elapsed+=delta_time;

        match self.state{
            AnimationState::Idle=>{}

            AnimationState::ShowingOriginal=>{
                if self.points.len()<=2{
                    return;
                }
                if self.elapsed >=1.0 {
                    self.elapsed=0.0;
                    self.state = AnimationState::Iterating;
                }
            }

            AnimationState::Iterating =>{

                if self.elapsed>=0.8 {
                    self.elapsed-=0.8;
        
                    self.current_points=iterate_points(&self.current_points);
        
                    self.iteration+=1;
        
                    if self.iteration==7 {
                        self.state=AnimationState::ShowingFinal;
                        // self.current_points=self.points.clone();
                        self.elapsed=0.0;
                        // self.iteration=0;
                    }
                }
            }

            AnimationState::ShowingFinal =>{
                if self.elapsed>=1.0{
                    self.current_points=self.points.clone();
                    self.iteration=0;
                    self.elapsed=0.0;
                    self.state=AnimationState::ShowingOriginal;
                }
            }
        }

    } 


    pub fn draw(&self) {
        for point in &self.points{
            draw_circle_lines(point.x as f32, point.y as f32, 5.0,2.0, POINT_COLOR);
            draw_circle(point.x as f32, point.y as f32, 2.0, POINT_COLOR);
        }

        if !matches!(self.state, AnimationState::Idle) {
            self.draw_lines();
        }

        self.draw_menu();
    }

    pub fn draw_lines(&self){

        for pair in self.current_points.windows(2){
            let current= &pair[0];
            let next =&pair[1];

            draw_line(current.x as f32, current.y as f32, next.x as f32, next.y as f32 , 2.0, CURVE_COLOR);
        }
    }

    pub fn draw_menu(&self){
        let panel_x=screen_width()-PANEL_WIDTH;

        draw_rectangle(panel_x, 0.0, PANEL_WIDTH, screen_height(), PANEL);

        draw_text("Chainkin", panel_x+20.0, 50.0, 28.0, ACCENT);
        draw_text("From lines to curves!", panel_x+20.0, 75.0, 16.0, TEXT_COLOR);

        draw_text("HOW TO USE", panel_x + 20.0, 140.0, 20.0, ACCENT);

        draw_text("1. Click to add points", panel_x + 20.0, 175.0, 16.0, TEXT_COLOR);
        draw_text("2. Press Enter to start", panel_x + 20.0, 205.0, 16.0, TEXT_COLOR);
        draw_text("3. Pay attention to Iteration:)", panel_x + 20.0, 235.0, 16.0, TEXT_COLOR);
        
        draw_text("SHORTCUTS", panel_x + 20.0, 310.0, 20.0, ACCENT);

        draw_text("Enter  -  Start", panel_x + 20.0, 345.0, 16.0, TEXT_COLOR);
        draw_text("C      -  Clear", panel_x + 20.0, 375.0, 16.0, TEXT_COLOR);
        draw_text("Esc    -  Quit", panel_x + 20.0, 405.0, 16.0, TEXT_COLOR);

        draw_text(
            "PROGRESS",
            panel_x + 20.0,
            470.0,
            20.0,
            TEXT_COLOR,
        );
        let counter=format!("Iteration:{}/7",self.iteration); 
        draw_text(
            &counter,
            panel_x + 20.0,
            505.0,
            22.0,
            TEXT_COLOR,
        );
    }
}