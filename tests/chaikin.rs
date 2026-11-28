use chaikin::animation::{Animation, STEP_SECONDS, STEPS};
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
fn count_grows_correctly_over_seven_iterations() {
    let mut points = zigzag(5);
    for _ in 0..STEPS {
        let n = points.len();
        points = chaikin(&points);
        assert_eq!(points.len(), 2 * n - 2);
    }
    assert_eq!(points.len(), 386);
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

#[test]
fn no_animation_below_two_points() {
    assert!(Animation::new(&[]).is_none());
    assert!(Animation::new(&zigzag(1)).is_none());
}

#[test]
fn two_point_animation_never_moves() {
    let input = zigzag(2);
    let mut animation = Animation::new(&input).unwrap();
    assert!(!animation.is_cycling());
    for _ in 0..20 {
        animation.update(STEP_SECONDS);
        assert_eq!(animation.step(), 0);
        assert_eq!(animation.curve(), input);
    }
}

#[test]
fn animation_plays_seven_steps_then_restarts() {
    let input = zigzag(4);
    let mut animation = Animation::new(&input).unwrap();
    for _ in 0..2 {
        for expected in 1..=STEPS {
            animation.update(STEP_SECONDS);
            assert_eq!(animation.step(), expected);
        }
        animation.update(STEP_SECONDS);
        assert_eq!(animation.step(), 0);
        assert_eq!(animation.curve(), input);
    }
}

#[test]
fn long_frame_advances_only_one_step() {
    let mut animation = Animation::new(&zigzag(3)).unwrap();
    animation.update(STEP_SECONDS * 50.0);
    assert_eq!(animation.step(), 1);
}

fn distance_to_segment(p: Point, a: Point, b: Point) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let nearest = a.lerp(b, t);
    (p.x - nearest.x).hypot(p.y - nearest.y)
}

#[test]
fn ends_stay_pinned_and_only_corners_move() {
    let input = zigzag(6);
    let mut animation = Animation::new(&input).unwrap();
    for _ in 0..=STEPS {
        let curve = animation.curve();
        assert_eq!(curve.first(), input.first());
        assert_eq!(curve.last(), input.last());

        // Every segment midpoint, end segments included, stays on the line.
        for s in input.windows(2) {
            let middle = s[0].lerp(s[1], 0.5);
            let nearest = curve
                .windows(2)
                .map(|c| distance_to_segment(middle, c[0], c[1]))
                .fold(f32::MAX, f32::min);
            assert!(nearest < 1e-3, "step {}: {nearest}", animation.step());
        }
        animation.update(STEP_SECONDS);
    }
}
