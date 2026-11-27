#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Point at fraction `t` of the way from `self` to `other`.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self::new(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
        )
    }
}

/// One iteration of Chaikin's corner cutting on an open polyline.
///
/// Every segment is replaced by its points at 25% and 75%, so `N >= 2`
/// inputs give `2N - 2` outputs. Fewer than 3 points have no corner to cut
/// and are returned unchanged.
pub fn chaikin(points: &[Point]) -> Vec<Point> {
    if points.len() < 3 {
        return points.to_vec();
    }

    points
        .windows(2)
        .flat_map(|s| [s[0].lerp(s[1], 0.25), s[0].lerp(s[1], 0.75)])
        .collect()
}
