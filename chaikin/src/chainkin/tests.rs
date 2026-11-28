use super::algorithm:: iterate_points;
use crate::point::Point;
#[test]
fn coordinates() {
    let points = [
        Point { x: 0.0, y: 0.0 },
        Point { x: 100.0, y: 0.0 },
        Point { x: 100.0, y: 100.0 },
        Point { x: 200.0, y: 100.0 },
    ];

    let expected = vec![
        Point { x: 0.0, y: 0.0 },
        Point { x: 25.0, y: 0.0 },
        Point { x: 75.0, y: 0.0 },
        Point { x: 100.0, y: 25.0 },
        Point { x: 100.0, y: 75.0 },
        Point { x: 125.0, y: 100.0 },
        Point { x: 175.0, y: 100.0 },
        Point { x: 200.0, y: 100.0 },
    ];

    assert_eq!(iterate_points(&points), expected);
}

#[test]
fn points_number() {
    let points1 = [Point { x: 0.0, y: 0.0 }, Point { x: 100.0, y: 0.0 }];
    let points2 = [
        Point { x: 0.0, y: 0.0 },
        Point { x: 100.0, y: 0.0 },
        Point { x: 100.0, y: 100.0 },
    ];
    let points3 = [
        Point { x: 0.0, y: 0.0 },
        Point { x: 100.0, y: 0.0 },
        Point { x: 100.0, y: 100.0 },
        Point { x: 200.0, y: 100.0 },
    ];

    println!("Point 2: {:#?}",iterate_points(&points2));
    println!("  ============================================ ");

    let l1=iterate_points(&points1).len();
    let l2=iterate_points(&points2).len();
    let l3=iterate_points(&points3).len();
    assert_eq!(l1, 2);
    assert_eq!(l2, 2*points2.len());
    assert_eq!(l3, 2*points3.len());
}

#[test]
fn edge_cases(){
    let points0:[Point;0]=[];
    let points1=[Point{x:0.0,y:0.0}];
    let points2=[Point{x:0.0,y:0.0},Point { x: 100.0, y: 0.0 }];

    assert_eq!(iterate_points(&points0), vec![]);
    assert_eq!(iterate_points(&points1), vec![Point{x:0.0,y:0.0}]);
    assert_eq!(iterate_points(&points2), vec![Point{x:0.0,y:0.0},Point { x: 100.0, y: 0.0 }]);
}