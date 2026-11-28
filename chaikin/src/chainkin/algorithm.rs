use crate::point::Point;

pub fn iterate_points(list: &[Point]) -> Vec<Point> {
    if list.len() <= 2 {
        return list.to_vec();
    }


    let mut new= vec![list[0].clone()];
    let mut iter= list.iter().peekable();

    while let Some(current)= iter.next(){
        if let Some(next)=iter.peek(){
            let q=Point::new(0.75*current.x+0.25*next.x,0.75*current.y+0.25*next.y);

            let r=Point::new(0.25*current.x+0.75*next.x,0.25*current.y+0.75*next.y);
            new.extend([q,r]);
        }else{
            new.push(current.clone());
        }

    }

    new
}
