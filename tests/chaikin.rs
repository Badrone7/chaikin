use chaikin::chaikin::{Point, chaikin};

fn assert_points(actual: &[Point], expected: &[(f32, f32)]) {
    assert_eq!(actual.len(), expected.len(), "got {actual:?}");
    for (a, &(x, y)) in actual.iter().zip(expected) {
        assert!(
            (a.x - x).abs() < 1e-4 && (a.y - y).abs() < 1e-4,
            "expected ({x}, {y}), got {a:?}"
        );
    }
}

fn zigzag(n: usize) -> Vec<Point> {
    (0..n)
        .map(|i| Point::new(i as f32 * 10.0, (i % 2) as f32 * 10.0))
        .collect()
}

#[test]
fn cuts_corners_at_25_and_75_percent() {
    let input = [
        Point::new(0.0, 0.0),
        Point::new(4.0, 8.0),
        Point::new(12.0, 0.0),
    ];
    assert_points(
        &chaikin(&input),
        &[(1.0, 2.0), (3.0, 6.0), (6.0, 6.0), (10.0, 2.0)],
    );
}

#[test]
fn handles_negative_and_reversed_segments() {
    let input = [
        Point::new(8.0, -4.0),
        Point::new(-8.0, 4.0),
        Point::new(-8.0, -12.0),
    ];
    assert_points(
        &chaikin(&input),
        &[(4.0, -2.0), (-4.0, 2.0), (-8.0, 0.0), (-8.0, -8.0)],
    );
}

#[test]
fn n_points_become_2n_minus_2() {
    for n in 3..20 {
        assert_eq!(chaikin(&zigzag(n)).len(), 2 * n - 2, "n = {n}");
    }
}
#[test]
fn does_not_modify_input() {
    let input = zigzag(4);
    let copy = input.clone();
    let _ = chaikin(&input);
    assert_eq!(input, copy);
}

#[test]
fn empty_input_stays_empty() {
    assert!(chaikin(&[]).is_empty());
}

#[test]
fn single_point_is_unchanged() {
    let input = [Point::new(3.0, 7.0)];
    assert_eq!(chaikin(&input), input);
}

#[test]
fn two_points_stay_a_straight_line() {
    let input = [Point::new(0.0, 0.0), Point::new(10.0, 10.0)];
    assert_eq!(chaikin(&input), input);
}
