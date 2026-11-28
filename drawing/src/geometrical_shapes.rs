use raster::{Color, Image};
use rand::Rng;

pub trait Drawable {
    fn draw(&self, img:&mut Image);
    fn color(&self) -> Color;
}

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

pub(super) fn random_color() -> Color {
    let mut rng = rand::thread_rng();
    Color::rgb(
        rng.gen_range(0..=225),
        rng.gen_range(0..=225),
        rng.gen_range(0..=225),
    )
}

pub struct Point{
    x:i32,
    y:i32,
    color: Color,
}

impl Point{
    pub fn new(x:i32,y:i32)->Self{
        Point { x,
             y,
            color: random_color(), }
    }
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        Point::new(rng.gen_range(0..width), rng.gen_range(0..height))
    }
}

impl Drawable for Point {
    fn draw(&self, image: &mut Image) {
        image.display(self.x, self.y, self.color());
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}

pub struct Line {
    pub a: Point,
    pub b: Point,
    pub color: Color,
}

impl Line {
    pub fn new(a: &Point, b: &Point) -> Self {
        let color = random_color();
        Line {
            a: Point::new(a.x, a.y),
            b: Point::new(b.x, b.y),
            color,
        }
    }
    pub(super) fn with_color(a: &Point, b: &Point, color: &Color) -> Self {
        Line {
            a: Point::new(a.x, a.y),
            b: Point::new(b.x, b.y),
            color: color.clone(),
        }
    }

    pub fn random(width: i32, height: i32) -> Self {
        Line::new(&Point::random(width, height), &Point::random(width, height))
    }
}