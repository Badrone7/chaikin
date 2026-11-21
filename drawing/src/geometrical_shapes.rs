use raster::{Color, Image};

pub trait Drawable {
    fn draw(&self, img:&mut Image);
    fn color(&self) -> Color;
}

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

pub struct Point{
    x:i32,
    y:i32,
}

impl Point{
    pub fn new(x:i32,y:i32)->Self{
        Point { x, y }
    }
}

impl Drawable for Point{
    fn draw(&self, img:&mut Image) {
        if img.check_pixel(self.x, self.y) {
            img.set_pixel(self.x, self.y, self.color());
        }
    }
    fn color(&self)-> Color{
         img.set_pixel(self.x, self.y, color)
    }
}

pub struct Line{
    a:Point,
    b:Point,
}

impl Line {
    pub fn new(a:&Point,b:&Point)-> Self{
        let &Point{x,y}=a;
        let &Point{x,y}=b;

        Line { a:Point { x, y },
            b }
    }
}