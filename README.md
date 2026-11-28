# chaikin

A step-by-step animation of [Chaikin's algorithm](https://www.cs.unc.edu/~dm/UNC/COMP258/LECTURES/Chaikins-Algorithm.pdf),
written in Rust with [macroquad](https://github.com/not-fl3/macroquad).

Place control points with the mouse, press `Enter`, and watch the corners get
smoothed over 7 iterations.

## Subject

Implement Chaikin's algorithm as a step-by-step animation on a canvas where the
user draws one or more points. The animation plays 7 steps and then restarts.
A [demo video](https://youtu.be/PbB2eKnA2QI) shows the expected application.

### Requirements

- The left mouse button places control points.
- Each control point is visible, surrounded by a small circle.
- `Enter` starts the animation, which cycles up to the 7th step and restarts.
- `Enter` with no points does nothing (a message is optional) and drawing stays
  possible.
- With one point, only the point is shown.
- With two points, a straight line is drawn.
- `Escape` closes the window.
- Chaikin's algorithm must be used.

### Required unit tests

- Coordinates of the new points after one iteration (cuts at 25% and 75%).
- Point count per iteration: an open curve of `N` points gives `2N - 2`.
- Inputs of 0, 1 and 2 points are handled without crashing.

## Getting started

### Prerequisites

- A recent stable Rust toolchain (the project uses the 2024 edition).
- A desktop session with OpenGL. On Debian or Ubuntu, if the window does not
  open, install the system libraries:

```sh
sudo apt install libx11-dev libxi-dev libgl1-mesa-dev
```

### Run

```sh
git clone https://learn.zone01oujda.ma/git/bguitoni/chaikin
cd chaikin
cargo run --release
```

### Test

```sh
cargo test
```

## Controls

| Input      | Action              |
|------------|---------------------|
| Left click | Add a control point |
| `Enter`    | Start the animation |
| `C`        | Clear the canvas    |
| `Escape`   | Quit                |

The keypad `Enter` works too.

## Behaviour

| Control points | After `Enter`                          |
|----------------|----------------------------------------|
| 0              | A reminder is shown, nothing else      |
| 1              | Only the point is shown                |
| 2              | A straight line, no animation          |
| 3 or more      | Steps 0 to 7 play in a loop            |

- Step 0 is the control polygon. Each step stays on screen for 0.7 seconds.
- Clicking after `Enter` adds the point and restarts from step 0.
- Pressing `Enter` again does not rewind a running animation.

## The algorithm

Chaikin's algorithm smooths a polyline by cutting its corners. One iteration
replaces every segment `P0 P1` with two points:

```
Q = 0.75 * P0 + 0.25 * P1      (25% along the segment)
R = 0.25 * P0 + 0.75 * P1      (75% along the segment)
```

The new line joins all the `Q` and `R` points in order. Repeating this converges
to a smooth curve (a quadratic B-spline).

For example, `(0,0) (4,8) (12,0)` becomes `(1,2) (3,6) (6,6) (10,2)`.

### Point count

An open line of `N` points has `N - 1` segments, so one iteration gives
`2N - 2` points. Starting from 5 control points:

| Step   | 0 | 1 | 2  | 3  | 4  | 5  | 6   | 7   |
|--------|---|---|----|----|----|----|-----|-----|
| Points | 5 | 8 | 14 | 26 | 50 | 98 | 194 | 386 |

### Keeping the ends in place

On its own, the output of each iteration starts and ends further from the first
and last control points. When drawing, both of those points are joined back to
the result with a straight piece, so:

- the line always starts and ends on the control points,
- the end pieces stay straight up to about the middle of the first and last
  segments,
- only the corners are rounded.

These two extra points exist only in the drawn frame. They are never fed into
the next iteration, and `chaikin()` itself returns exactly `2N - 2` points.

## Code structure

```
chaikin/
├── Cargo.toml
├── src/
│   ├── lib.rs          # exposes the modules to the app and the tests
│   ├── chaikin.rs      # Point and the algorithm
│   ├── animation.rs    # precomputed frames and step timing
│   └── main.rs         # window, input and rendering
└── tests/
    └── chaikin.rs      # tests
```

The algorithm and the animation do not depend on macroquad, so they are tested
without opening a window.

### `src/chaikin.rs`

- `Point`: a 2D point. `lerp(other, t)` returns the point at fraction `t` of the
  way to `other`.
- `chaikin(&[Point]) -> Vec<Point>`: one iteration. The input is not modified.
  Fewer than 3 points have no corner, so they are returned unchanged.

### `src/animation.rs`

- `STEPS` (7) and `STEP_SECONDS` (0.7) control the animation.
- `Animation::new` computes every frame once. It returns `None` below 2 points,
  and builds a single frame for exactly 2.
- `Animation::update(dt)` advances the clock and wraps from step 7 to step 0. It
  moves at most one step per call, so a slow frame never skips a step.
- `Animation::curve` returns the line to draw for the current step.

### `src/main.rs`

`App` holds the control points and the animation. Each frame, the main loop reads
the input, advances the animation by the frame time, then draws the line, the
control points and a status message.

## Tests

| Test                                        | Checks                                |
|---------------------------------------------|---------------------------------------|
| `cuts_corners_at_25_and_75_percent`         | Coordinates after one iteration       |
| `handles_negative_and_reversed_segments`    | Coordinates with negative values      |
| `n_points_become_2n_minus_2`                | Point count for 3 to 19 points        |
| `count_grows_correctly_over_seven_iterations` | Point count over all 7 iterations   |
| `does_not_modify_input`                     | The input is left untouched           |
| `empty_input_stays_empty`                   | 0 points                              |
| `single_point_is_unchanged`                 | 1 point                               |
| `two_points_stay_a_straight_line`           | 2 points                              |
| `no_animation_below_two_points`             | No animation for 0 or 1 point         |
| `two_point_animation_never_moves`           | 2 points never cycle                  |
| `animation_plays_seven_steps_then_restarts` | Steps 1 to 7, then back to 0          |
| `long_frame_advances_only_one_step`         | A stalled frame does not skip steps   |
| `ends_stay_pinned_and_only_corners_move`    | Fixed ends, segment midpoints kept    |
