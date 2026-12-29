// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Human-like mouse trajectories and click timing over Chrome DevTools Protocol (CDP).

use anyhow::Result;
use serde_json::{Value, json};
use std::f64::consts::{PI, TAU};
use std::time::Duration;
use tokio::time::Instant;

use crate::cdp::CdpConnection;

/// Nominal display polling rate in hertz for generated mouse samples.
const SAMPLE_HZ: f64 = 60.0;

/// Base Fitts's law intercept in milliseconds.
const FITTS_INTERCEPT_MS: f64 = 309.0;

/// Fitts's law slope in milliseconds per bit of index of difficulty.
const FITTS_SLOPE_MS: f64 = 112.0;

/// Default target width in pixels when the element size is not known.
const DEFAULT_TARGET_WIDTH_PX: f64 = 40.0;

/// Standard deviation for the log-normal duration multiplier.
const DURATION_LOG_STD: f64 = 0.25;

/// Minimum generated movement duration in milliseconds.
const MIN_DURATION_MS: f64 = 80.0;

/// Maximum generated movement duration in milliseconds.
const MAX_DURATION_MS: f64 = 1800.0;

/// Minimum hover delay in milliseconds between arrival and button press.
const MIN_PRE_PRESS_MS: f64 = 25.0;

/// Maximum hover delay in milliseconds between arrival and button press.
const MAX_PRE_PRESS_MS: f64 = 110.0;

/// Minimum button hold duration in milliseconds between press and release.
const MIN_HOLD_MS: f64 = 55.0;

/// Maximum button hold duration in milliseconds between press and release.
const MAX_HOLD_MS: f64 = 145.0;

/// Standard deviation in pixels for fallback click offset when target size is unknown.
const FALLBACK_OFFSET_STD_PX: f64 = 1.5;

/// Maximum absolute fallback click offset in pixels when target size is unknown.
const FALLBACK_OFFSET_LIMIT_PX: f64 = 3.0;

/// W3C pointer pressure for a pressed mouse button.
const MOUSE_PRESSED_FORCE: f64 = 0.5;

/// W3C pointer pressure when no mouse button is pressed.
const MOUSE_RELEASED_FORCE: f64 = 0.0;

/// Two-dimensional viewport coordinate in CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    /// Horizontal viewport coordinate.
    x: f64,
    /// Vertical viewport coordinate.
    y: f64,
}

/// One timed mouse sample ready for playback over CDP.
#[derive(Debug, Clone, Copy, PartialEq)]
struct TrajectorySample {
    /// Elapsed time in milliseconds from the start of the movement.
    time_ms: f64,
    /// Rounded horizontal viewport coordinate.
    x: f64,
    /// Rounded vertical viewport coordinate.
    y: f64,
}

/// Optional target dimensions used to compute a safe off-center click offset.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ClickTargetSize {
    /// Target width in CSS pixels.
    pub(crate) width: f64,
    /// Target height in CSS pixels.
    pub(crate) height: f64,
}

impl ClickTargetSize {
    /// Extracts finite positive `width` and `height` values from a JSON point object.
    pub(crate) fn from_value(point: &Value) -> Option<Self> {
        let width = point.get("width").and_then(Value::as_f64)?;
        let height = point.get("height").and_then(Value::as_f64)?;
        if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 {
            Some(Self { width, height })
        } else {
            None
        }
    }
}

/// Tracks the last dispatched pointer position for one browser engine instance.
#[derive(Debug, Default)]
pub(crate) struct PointerState {
    /// Last viewport position sent to Chrome, or `None` before the first move.
    last_position: Option<Point>,
}

impl PointerState {
    /// Clears the stored pointer position when the browser stops or resets.
    pub(crate) fn reset(&mut self) {
        self.last_position = None;
    }

    /// Returns the starting point for a move toward `target`.
    ///
    /// Before the first move, picks a point offset from `target` inside the viewport
    /// so the pointer does not teleport from the origin.
    fn start_for(&self, target: Point, rng: &mut Rng) -> Point {
        if let Some(pos) = self.last_position {
            return pos;
        }
        let angle = rng.uniform(0.0, TAU);
        let distance = rng.uniform(120.0, 320.0);
        let raw_x = target.x + angle.cos() * distance;
        let raw_y = target.y + angle.sin() * distance;
        Point {
            x: raw_x.clamp(8.0, 1272.0).round(),
            y: raw_y.clamp(8.0, 712.0).round(),
        }
    }

    /// Stores the most recently dispatched viewport position.
    fn set_position(&mut self, point: Point) {
        self.last_position = Some(point);
    }
}

/// Small SplitMix64 pseudo-random number generator seeded from `uuid::Uuid::new_v4`.
struct Rng {
    /// Internal generator state.
    state: u64,
    /// Cached second standard normal sample from the Box-Muller transform.
    spare_normal: Option<f64>,
}

impl Rng {
    /// Creates a new generator seeded from operating system randomness via UUID v4.
    fn from_os() -> Self {
        let bytes = *uuid::Uuid::new_v4().as_bytes();
        let mut seed_bytes = [0u8; 8];
        seed_bytes.copy_from_slice(&bytes[..8]);
        Self {
            state: u64::from_le_bytes(seed_bytes),
            spare_normal: None,
        }
    }

    /// Returns the next uniformly distributed `u64` value.
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Returns a uniformly distributed `f64` in `[0.0, 1.0)`.
    fn unit_f64(&mut self) -> f64 {
        let bits = self.next_u64() >> 11;
        (bits as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    /// Returns a uniformly distributed `f64` in `[low, high]`.
    fn uniform(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit_f64()
    }

    /// Returns a normally distributed `f64` with mean `mean` and standard deviation `std_dev`.
    fn gauss(&mut self, mean: f64, std_dev: f64) -> f64 {
        if let Some(spare) = self.spare_normal.take() {
            return mean + std_dev * spare;
        }
        let u1 = self.unit_f64().max(1e-12);
        let u2 = self.unit_f64();
        let mag = (-2.0 * u1.ln()).sqrt();
        let z0 = mag * (TAU * u2).cos();
        let z1 = mag * (TAU * u2).sin();
        self.spare_normal = Some(z1);
        mean + std_dev * z0
    }

    /// Returns a log-normal multiplier with log-mean `0.0` and log-standard deviation `sigma`.
    fn lognorm_unit(&mut self, sigma: f64) -> f64 {
        (sigma * self.gauss(0.0, 1.0)).exp()
    }
}

/// Evaluates the minimum-jerk progress curve from `0.0` to `1.0`.
///
/// Both velocity and acceleration are zero at `u = 0.0` and `u = 1.0`.
fn min_jerk(u: f64) -> f64 {
    let clamped = u.clamp(0.0, 1.0);
    let c3 = clamped * clamped * clamped;
    let c4 = c3 * clamped;
    let c5 = c4 * clamped;
    10.0 * c3 - 15.0 * c4 + 6.0 * c5
}

/// Computes a movement duration in milliseconds with Fitts's law and human variability.
fn duration_ms(distance: f64, width: f64, rng: &mut Rng) -> f64 {
    let safe_width = width.max(1.0);
    let base = FITTS_INTERCEPT_MS + FITTS_SLOPE_MS * (distance / safe_width + 1.0).log2();
    let varied = base * rng.lognorm_unit(DURATION_LOG_STD);
    varied.clamp(MIN_DURATION_MS, MAX_DURATION_MS)
}

/// Computes an off-center click point that stays inside the target element.
fn jitter_click_target(target: Point, size: Option<ClickTargetSize>, rng: &mut Rng) -> Point {
    let (dx, dy) = if let Some(s) = size {
        let max_dx = (s.width * 0.25).min(12.0);
        let max_dy = (s.height * 0.25).min(12.0);
        let sx = (s.width * 0.12).max(0.5);
        let sy = (s.height * 0.12).max(0.5);
        (
            rng.gauss(0.0, sx).clamp(-max_dx, max_dx),
            rng.gauss(0.0, sy).clamp(-max_dy, max_dy),
        )
    } else {
        (
            rng.gauss(0.0, FALLBACK_OFFSET_STD_PX)
                .clamp(-FALLBACK_OFFSET_LIMIT_PX, FALLBACK_OFFSET_LIMIT_PX),
            rng.gauss(0.0, FALLBACK_OFFSET_STD_PX)
                .clamp(-FALLBACK_OFFSET_LIMIT_PX, FALLBACK_OFFSET_LIMIT_PX),
        )
    };
    Point {
        x: (target.x + dx).max(0.0).round(),
        y: (target.y + dy).max(0.0).round(),
    }
}

/// Generates a two-phase minimum-jerk mouse path with arc bow, noise, and pixel deduplication.
fn generate_path(start: Point, end: Point, width: f64, rng: &mut Rng) -> Vec<TrajectorySample> {
    let target_x = end.x.round();
    let target_y = end.y.round();
    let dx = target_x - start.x;
    let dy = target_y - start.y;
    let dist = dx.hypot(dy);
    if dist < 1.0 {
        return vec![TrajectorySample {
            time_ms: 0.0,
            x: target_x,
            y: target_y,
        }];
    }

    let ux = dx / dist;
    let uy = dy / dist;
    let nx = -uy;
    let ny = ux;
    let total = duration_ms(dist, width, rng);

    let along = dist * rng.gauss(0.95, 0.04);
    let across = dist * rng.gauss(0.0, 0.03);
    let first_ms = (total * rng.uniform(0.5, 0.7)).max(1.0);
    let fix_start = first_ms * rng.uniform(0.7, 0.95);
    let fix_ms = (total - fix_start).max(1.0);
    let bow = dist * rng.gauss(0.0, 0.05);

    let step_ms = 1000.0 / SAMPLE_HZ;
    let mut points: Vec<TrajectorySample> = Vec::with_capacity((total / step_ms) as usize + 4);
    let mut t = 0.0;
    let mut noise = 0.0;
    let mut last_path: Option<(f64, f64)> = None;

    loop {
        let p1 = min_jerk(t / first_ms);
        let p2 = min_jerk((t - fix_start) / fix_ms);
        let s = along * p1 + (dist - along) * p2;
        let lateral = across * p1 - across * p2 + bow * (PI * p1).sin();
        let speed = match last_path {
            None => 0.0,
            Some((prev_s, prev_lat)) => (s - prev_s).hypot(lateral - prev_lat),
        };
        noise = 0.8 * noise + rng.gauss(0.0, 0.02) * speed;
        last_path = Some((s, lateral));

        let w = lateral + noise * (1.0 - p2);
        let x = (start.x + ux * s + nx * w).round();
        let y = (start.y + uy * s + ny * w).round();

        let is_duplicate = points.last().is_some_and(|prev| {
            (prev.x - x).abs() < f64::EPSILON && (prev.y - y).abs() < f64::EPSILON
        });
        if !is_duplicate {
            points.push(TrajectorySample { time_ms: t, x, y });
        }

        if t >= total {
            break;
        }
        let jittered_step = (step_ms + rng.gauss(0.0, 0.6)).max(4.0);
        t = (t + jittered_step).min(total);
    }

    if let Some(last) = points.last_mut() {
        last.x = target_x;
        last.y = target_y;
    } else {
        points.push(TrajectorySample {
            time_ms: total,
            x: target_x,
            y: target_y,
        });
    }

    points
}

/// Dispatches a single CDP `mouseMoved` event with zero button force.
async fn dispatch_mouse_moved(cdp: &CdpConnection, x: f64, y: f64) -> Result<()> {
    cdp.call(
        "Input.dispatchMouseEvent",
        json!({
            "type": "mouseMoved",
            "x": x,
            "y": y,
            "force": MOUSE_RELEASED_FORCE,
            "pointerType": "mouse",
        }),
    )
    .await?;
    Ok(())
}

/// Plays a timed trajectory over CDP without cumulative sleep drift.
async fn play_trajectory(cdp: &CdpConnection, path: &[TrajectorySample]) -> Result<()> {
    let start = Instant::now();
    for sample in path {
        let target_instant = start + Duration::from_secs_f64(sample.time_ms / 1000.0);
        let now = Instant::now();
        if target_instant > now {
            tokio::time::sleep(target_instant - now).await;
        }
        dispatch_mouse_moved(cdp, sample.x, sample.y).await?;
    }
    Ok(())
}

/// Moves the mouse along a human-like trajectory to `(x, y)` and updates `state`.
pub(crate) async fn move_human(
    cdp: &CdpConnection,
    state: &mut PointerState,
    x: f64,
    y: f64,
    target_width: f64,
) -> Result<()> {
    let mut rng = Rng::from_os();
    let target = Point {
        x: x.round(),
        y: y.round(),
    };
    let start = state.start_for(target, &mut rng);
    let path = generate_path(start, target, target_width, &mut rng);
    play_trajectory(cdp, &path).await?;
    state.set_position(target);
    Ok(())
}

/// Moves to `(x, y)` with a small off-center offset and performs a left click with W3C pressure.
pub(crate) async fn click_human(
    cdp: &CdpConnection,
    state: &mut PointerState,
    x: f64,
    y: f64,
    size: Option<ClickTargetSize>,
) -> Result<()> {
    let mut rng = Rng::from_os();
    let raw_target = Point { x, y };
    let target = jitter_click_target(raw_target, size, &mut rng);
    let width = size
        .map(|s| s.width.min(s.height))
        .unwrap_or(DEFAULT_TARGET_WIDTH_PX);
    let start = state.start_for(target, &mut rng);
    let path = generate_path(start, target, width, &mut rng);
    play_trajectory(cdp, &path).await?;
    state.set_position(target);

    let pre_press_ms = rng.uniform(MIN_PRE_PRESS_MS, MAX_PRE_PRESS_MS);
    tokio::time::sleep(Duration::from_secs_f64(pre_press_ms / 1000.0)).await;

    cdp.call(
        "Input.dispatchMouseEvent",
        json!({
            "type": "mousePressed",
            "x": target.x,
            "y": target.y,
            "button": "left",
            "buttons": 1,
            "clickCount": 1,
            "force": MOUSE_PRESSED_FORCE,
            "pointerType": "mouse",
        }),
    )
    .await?;

    let hold_ms = rng.uniform(MIN_HOLD_MS, MAX_HOLD_MS);
    tokio::time::sleep(Duration::from_secs_f64(hold_ms / 1000.0)).await;

    cdp.call(
        "Input.dispatchMouseEvent",
        json!({
            "type": "mouseReleased",
            "x": target.x,
            "y": target.y,
            "button": "left",
            "buttons": 0,
            "clickCount": 1,
            "force": MOUSE_RELEASED_FORCE,
            "pointerType": "mouse",
        }),
    )
    .await?;
    Ok(())
}

/// Default width helper exposed to `engine.rs` for plain `mouse_move` calls.
pub(crate) fn default_target_width() -> f64 {
    DEFAULT_TARGET_WIDTH_PX
}
