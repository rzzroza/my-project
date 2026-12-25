//! Landscape-locked spherical orbit camera, exponential damping, touch gestures, and trauma shake.

use bevy_ecs::prelude::{
    Component, Message, MessageReader, MessageWriter, Query, Res, ResMut, Resource, With,
};
use bevy_input::touch::{TouchInput, TouchPhase};
use bevy_math::{Dir3, Vec2, Vec3};
use bevy_time::Time;
use bevy_transform::components::Transform;
use std::f64::consts::TAU;

/// Default Landscape camera focus target from `README.md` Section 11.1.
pub const DEFAULT_TARGET: Vec3 = Vec3::new(0.0, 10.0, -6.0);
/// Default Landscape orbit azimuth angle (radians).
pub const DEFAULT_THETA: f32 = 0.0;
/// Default Landscape orbit polar angle from +Y zenith (radians).
pub const DEFAULT_PHI: f32 = 1.25;
/// Default Landscape camera distance from `DEFAULT_TARGET`.
pub const DEFAULT_DIST: f32 = 195.0;

/// Minimum allowed polar angle (overhead limit, radians).
pub const MIN_PHI: f32 = 0.06;
/// Maximum allowed polar angle (horizon limit, radians).
pub const MAX_PHI: f32 = 1.56;
/// Minimum allowed camera distance.
pub const MIN_DIST: f32 = 5.0;
/// Maximum allowed camera distance.
pub const MAX_DIST: f32 = 900.0;
/// Minimum allowed camera world Y coordinate (above room floor at `y = -60`).
pub const CAMERA_FLOOR_Y: f32 = -56.0;
/// Perspective vertical FOV in degrees.
pub const CAMERA_FOV_DEGREES: f32 = 50.0;

/// Seconds Auto-Director yields control after manual Host touch input.
pub const HOST_OVERRIDE_SECS: f32 = 8.0;

const TAP_MAX_TRAVEL_PX: f32 = 10.0;
const DOUBLE_TAP_WINDOW_SECS: f64 = 0.32;
const DOUBLE_TAP_MAX_DIST_PX: f32 = 24.0;
const MAX_TRACKED_TOUCHES: usize = 4;

const ORBIT_SENSITIVITY_THETA: f32 = 0.0055;
const ORBIT_SENSITIVITY_PHI: f32 = 0.0048;
const PAN_SENSITIVITY_PER_DIST: f32 = 0.0018;
const TRAUMA_DECAY_RATE: f32 = 2.2;
const DAMPING_BASE: f32 = 0.0008;

/// Marker component attached to the primary 3D Landscape camera entity.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct MainOrbitCamera;

/// Single-tap screen event emitted when a touch lifts with `< 10 px` travel and is not a double-tap.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct CameraTapEvent {
    pub position: Vec2,
}

/// Spherical orbit camera state with exponential damping, floor clamping, and trauma shake.
#[derive(Resource, Clone, Debug)]
pub struct OrbitCamera {
    pub target: Vec3,
    pub goal_target: Vec3,
    pub theta: f32,
    pub goal_theta: f32,
    pub phi: f32,
    pub goal_phi: f32,
    pub dist: f32,
    pub goal_dist: f32,
    pub trauma: f32,
    pub host_override_rem: f32,
    pub max_shake_offset: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            target: DEFAULT_TARGET,
            goal_target: DEFAULT_TARGET,
            theta: DEFAULT_THETA,
            goal_theta: DEFAULT_THETA,
            phi: DEFAULT_PHI,
            goal_phi: DEFAULT_PHI,
            dist: DEFAULT_DIST,
            goal_dist: DEFAULT_DIST,
            trauma: 0.0,
            host_override_rem: 0.0,
            max_shake_offset: 1.6,
        }
    }
}

impl OrbitCamera {
    /// Resets the camera goals to the canonical Landscape establishing view.
    pub fn reset_landscape_default(&mut self) {
        self.goal_target = DEFAULT_TARGET;
        self.goal_theta = DEFAULT_THETA;
        self.goal_phi = DEFAULT_PHI;
        self.goal_dist = DEFAULT_DIST;
    }

    /// Sets smooth goal coordinates for Auto-Director or tap-focus transitions.
    pub fn fly_to(&mut self, target: Vec3, dist: f32, phi: Option<f32>) {
        self.goal_target = target;
        self.goal_dist = dist.clamp(MIN_DIST, MAX_DIST);
        if let Some(p) = phi {
            self.goal_phi = p.clamp(MIN_PHI, MAX_PHI);
        }
    }

    /// Applies an angular orbit delta and clamps polar angle `goal_phi` within `[MIN_PHI, MAX_PHI]`.
    pub fn apply_orbit_delta(&mut self, d_theta: f32, d_phi: f32) {
        self.goal_theta += d_theta;
        self.goal_phi = (self.goal_phi + d_phi).clamp(MIN_PHI, MAX_PHI);
    }

    /// Scales `goal_dist` by `factor` (values `> 1.0` zoom out, `< 1.0` zoom in) within `[MIN_DIST, MAX_DIST]`.
    pub fn apply_zoom_factor(&mut self, factor: f32) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        self.goal_dist = (self.goal_dist * factor).clamp(MIN_DIST, MAX_DIST);
    }

    /// Pans `goal_target` across the camera's ground plane proportional to current distance.
    pub fn apply_pan(&mut self, delta_screen: Vec2) {
        let right = Vec3::new(self.theta.cos(), 0.0, -self.theta.sin());
        let forward_flat = Vec3::new(self.theta.sin(), 0.0, self.theta.cos());
        let scale = self.dist * PAN_SENSITIVITY_PER_DIST;
        self.goal_target -= right * (delta_screen.x * scale);
        self.goal_target += forward_flat * (delta_screen.y * scale);
        self.goal_target.x = self.goal_target.x.clamp(-240.0, 240.0);
        self.goal_target.z = self.goal_target.z.clamp(-240.0, 240.0);
        self.goal_target.y = self.goal_target.y.clamp(-20.0, 140.0);
    }

    /// Marks manual Host touch interaction so Auto-Director pauses temporarily.
    pub fn mark_host_override(&mut self) {
        self.host_override_rem = HOST_OVERRIDE_SECS;
    }

    /// Returns true while Auto-Director should yield to manual Host framing.
    #[must_use]
    pub fn is_host_overriding(&self) -> bool {
        self.host_override_rem > 0.0
    }

    /// Adds explosion/impact camera trauma clamped to `[0.0, 1.0]`.
    pub fn add_trauma(&mut self, amount: f32) {
        if !amount.is_finite() || amount <= 0.0 {
            return;
        }
        self.trauma = (self.trauma + amount).clamp(0.0, 1.0);
    }

    /// Advances exponential damping, trauma decay, and host-override timer by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);
        if dt == 0.0 {
            return;
        }
        let k = 1.0 - DAMPING_BASE.powf(dt);
        self.target = self.target.lerp(self.goal_target, k);
        self.theta += (self.goal_theta - self.theta) * k;
        self.phi = (self.phi + (self.goal_phi - self.phi) * k).clamp(MIN_PHI, MAX_PHI);
        self.dist = (self.dist + (self.goal_dist - self.dist) * k).clamp(MIN_DIST, MAX_DIST);
        self.trauma = (self.trauma - dt * TRAUMA_DECAY_RATE).max(0.0);
        self.host_override_rem = (self.host_override_rem - dt).max(0.0);
    }

    /// Computes world camera position from spherical coordinates with room-floor clamping.
    #[must_use]
    pub fn camera_position(&self) -> Vec3 {
        let sin_phi = self.phi.sin();
        let cos_phi = self.phi.cos();
        let x = self.target.x + self.dist * sin_phi * self.theta.sin();
        let y = (self.target.y + self.dist * cos_phi).max(CAMERA_FLOOR_Y);
        let z = self.target.z + self.dist * sin_phi * self.theta.cos();
        Vec3::new(x, y, z)
    }

    /// Computes quadratic trauma micro-shake offset using `f64` wrapped phases (24-hour anti-drift).
    #[must_use]
    pub fn shake_offset(&self, elapsed_secs: f64) -> Vec3 {
        if self.trauma <= 0.0 {
            return Vec3::ZERO;
        }
        let mag = self.trauma * self.trauma * self.max_shake_offset;
        let ax = ((elapsed_secs * 29.0) % TAU) as f32;
        let ay = ((elapsed_secs * 37.0) % TAU) as f32;
        let az = ((elapsed_secs * 43.0) % TAU) as f32;
        Vec3::new(
            (ax.sin() + (ax * 1.7).cos()) * 0.5 * mag,
            (ay.cos() + (ay * 1.3).sin()) * 0.35 * mag,
            (az.sin() - (az * 1.9).cos()) * 0.4 * mag,
        )
    }
}

#[derive(Clone, Copy, Debug)]
struct TrackedTouch {
    id: u64,
    pos: Vec2,
    max_travel: f32,
}

/// Fixed-capacity mobile multi-touch recognizer (zero heap allocations).
#[derive(Resource, Clone, Debug, Default)]
pub struct TouchGestureState {
    slots: [Option<TrackedTouch>; MAX_TRACKED_TOUCHES],
    prev_pinch_dist: Option<f32>,
    prev_centroid: Option<Vec2>,
    multi_touch_used: bool,
    last_tap: Option<(f64, Vec2)>,
}

impl TouchGestureState {
    fn active_count(&self) -> usize {
        self.slots.iter().filter(|s| s.is_some()).count()
    }

    fn find_slot(&self, id: u64) -> Option<usize> {
        self.slots
            .iter()
            .position(|slot| matches!(slot, Some(t) if t.id == id))
    }

    fn first_two_positions(&self) -> Option<(Vec2, Vec2)> {
        let mut iter = self.slots.iter().flatten().map(|t| t.pos);
        Some((iter.next()?, iter.next()?))
    }

    fn sync_multi_touch_baseline(&mut self) {
        if let Some((a, b)) = self.first_two_positions() {
            self.prev_pinch_dist = Some(a.distance(b).max(1.0));
            self.prev_centroid = Some((a + b) * 0.5);
            self.multi_touch_used = true;
        } else {
            self.prev_pinch_dist = None;
            self.prev_centroid = None;
        }
    }

    /// Processes a single Bevy `TouchInput` event, updating `OrbitCamera` and returning a tap coordinate when recognized.
    pub fn handle_touch_event(
        &mut self,
        event: TouchInput,
        now_secs: f64,
        camera: &mut OrbitCamera,
    ) -> Option<Vec2> {
        match event.phase {
            TouchPhase::Started => {
                if let Some(idx) = self.find_slot(event.id) {
                    self.slots[idx] = Some(TrackedTouch {
                        id: event.id,
                        pos: event.position,
                        max_travel: 0.0,
                    });
                } else if let Some(empty_idx) = self.slots.iter().position(|s| s.is_none()) {
                    self.slots[empty_idx] = Some(TrackedTouch {
                        id: event.id,
                        pos: event.position,
                        max_travel: 0.0,
                    });
                }
                if self.active_count() >= 2 {
                    self.sync_multi_touch_baseline();
                } else {
                    self.multi_touch_used = false;
                }
                None
            }
            TouchPhase::Moved => {
                let Some(idx) = self.find_slot(event.id) else {
                    return None;
                };
                let prev_pos = self.slots[idx].map_or(event.position, |t| t.pos);
                let delta = event.position - prev_pos;
                if let Some(slot) = &mut self.slots[idx] {
                    slot.pos = event.position;
                    slot.max_travel += delta.length();
                }

                let active = self.active_count();
                if active >= 2 {
                    if let Some((a, b)) = self.first_two_positions() {
                        let dist_now = a.distance(b).max(1.0);
                        let centroid_now = (a + b) * 0.5;
                        if let Some(prev_d) = self.prev_pinch_dist {
                            camera.apply_zoom_factor(prev_d / dist_now);
                        }
                        if let Some(prev_c) = self.prev_centroid {
                            camera.apply_pan(centroid_now - prev_c);
                        }
                        self.prev_pinch_dist = Some(dist_now);
                        self.prev_centroid = Some(centroid_now);
                        camera.mark_host_override();
                    }
                } else if active == 1 && !self.multi_touch_used {
                    camera.apply_orbit_delta(
                        -delta.x * ORBIT_SENSITIVITY_THETA,
                        -delta.y * ORBIT_SENSITIVITY_PHI,
                    );
                    camera.mark_host_override();
                }
                None
            }
            TouchPhase::Ended => {
                let lifted = self.find_slot(event.id).and_then(|idx| self.slots[idx].take());
                let remaining = self.active_count();
                if remaining < 2 {
                    self.prev_pinch_dist = None;
                    self.prev_centroid = None;
                }
                let was_multi = self.multi_touch_used;
                if remaining == 0 {
                    self.multi_touch_used = false;
                }

                let Some(touch) = lifted else {
                    return None;
                };
                let final_travel = touch.max_travel + (event.position - touch.pos).length();
                if was_multi || remaining > 0 || final_travel >= TAP_MAX_TRAVEL_PX {
                    return None;
                }

                if let Some((prev_t, prev_pos)) = self.last_tap
                    && (now_secs - prev_t) <= DOUBLE_TAP_WINDOW_SECS
                    && event.position.distance(prev_pos) <= DOUBLE_TAP_MAX_DIST_PX
                {
                    self.last_tap = None;
                    camera.reset_landscape_default();
                    camera.mark_host_override();
                    return None;
                }

                self.last_tap = Some((now_secs, event.position));
                Some(event.position)
            }
            TouchPhase::Canceled => {
                if let Some(idx) = self.find_slot(event.id) {
                    self.slots[idx] = None;
                }
                if self.active_count() < 2 {
                    self.prev_pinch_dist = None;
                    self.prev_centroid = None;
                }
                if self.active_count() == 0 {
                    self.multi_touch_used = false;
                }
                None
            }
        }
    }
}

/// Spawns the Landscape 3D perspective camera entity for mobile rendering.
#[cfg(feature = "mobile_app")]
pub fn setup_landscape_camera(mut commands: bevy::prelude::Commands, orbit: Res<OrbitCamera>) {
    use bevy::prelude::{Camera3d, PerspectiveProjection, Projection, default};

    let perspective = PerspectiveProjection {
        fov: CAMERA_FOV_DEGREES.to_radians(),
        far: 1600.0,
        ..default()
    };

    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(perspective),
        Transform::from_translation(orbit.camera_position()).looking_at(orbit.target, Dir3::Y),
        MainOrbitCamera,
    ));
}

/// Consumes mobile touch events and dispatches single-tap events for picking.
pub fn process_touch_camera_input(
    time: Res<Time>,
    mut touch_events: MessageReader<TouchInput>,
    mut gesture: ResMut<TouchGestureState>,
    mut orbit: ResMut<OrbitCamera>,
    mut tap_writer: MessageWriter<CameraTapEvent>,
) {
    let now = time.elapsed_secs_f64();
    for &event in touch_events.read() {
        if let Some(position) = gesture.handle_touch_event(event, now, &mut orbit) {
            tap_writer.write(CameraTapEvent { position });
        }
    }
}

/// Applies damped spherical orbit coordinates and trauma shake to the active camera `Transform`.
pub fn update_orbit_camera_transform(
    time: Res<Time>,
    mut orbit: ResMut<OrbitCamera>,
    mut query: Query<&mut Transform, With<MainOrbitCamera>>,
) {
    orbit.step(time.delta_secs());
    let shake = orbit.shake_offset(time.elapsed_secs_f64());
    let pos = orbit.camera_position() + shake;
    let look_target = orbit.target + shake * 0.35;
    for mut transform in &mut query {
        transform.translation = pos;
        transform.look_at(look_target, Dir3::Y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_ecs::entity::Entity;

    fn touch(id: u64, phase: TouchPhase, x: f32, y: f32) -> TouchInput {
        TouchInput {
            phase,
            position: Vec2::new(x, y),
            window: Entity::PLACEHOLDER,
            force: None,
            id,
        }
    }

    #[test]
    fn orbit_clamps_phi_dist_and_room_floor() {
        let mut cam = OrbitCamera::default();
        cam.apply_orbit_delta(1.0, 10.0);
        assert_eq!(cam.goal_phi, MAX_PHI);
        cam.apply_orbit_delta(0.0, -50.0);
        assert_eq!(cam.goal_phi, MIN_PHI);

        cam.apply_zoom_factor(0.001);
        assert_eq!(cam.goal_dist, MIN_DIST);
        cam.apply_zoom_factor(500.0);
        assert_eq!(cam.goal_dist, MAX_DIST);

        cam.target = Vec3::new(0.0, -80.0, 0.0);
        cam.phi = MAX_PHI;
        cam.dist = 200.0;
        assert!(cam.camera_position().y >= CAMERA_FLOOR_Y);
    }

    #[test]
    fn damping_converges_and_trauma_decays() {
        let mut cam = OrbitCamera::default();
        cam.fly_to(Vec3::new(40.0, 20.0, -15.0), 95.0, Some(1.0));
        cam.add_trauma(0.8);
        assert!(cam.shake_offset(1.25).length() > 0.0);

        for _ in 0..120 {
            cam.step(1.0 / 60.0);
        }
        assert!(cam.target.distance(cam.goal_target) < 0.05);
        assert!((cam.dist - 95.0).abs() < 0.05);
        assert_eq!(cam.trauma, 0.0);
        assert_eq!(cam.shake_offset(3.5), Vec3::ZERO);
    }

    #[test]
    fn one_finger_drag_orbits_and_sets_host_override() {
        let mut cam = OrbitCamera::default();
        let mut gesture = TouchGestureState::default();

        assert_eq!(
            gesture.handle_touch_event(touch(1, TouchPhase::Started, 200.0, 200.0), 1.0, &mut cam),
            None
        );
        gesture.handle_touch_event(touch(1, TouchPhase::Moved, 300.0, 240.0), 1.05, &mut cam);
        assert!(cam.goal_theta < DEFAULT_THETA);
        assert!(cam.goal_phi < DEFAULT_PHI);
        assert!(cam.is_host_overriding());

        // Drag travel > 10 px must not emit a tap on release.
        assert_eq!(
            gesture.handle_touch_event(touch(1, TouchPhase::Ended, 300.0, 240.0), 1.10, &mut cam),
            None
        );
    }

    #[test]
    fn two_finger_pinch_zooms_without_triggering_tap() {
        let mut cam = OrbitCamera::default();
        let mut gesture = TouchGestureState::default();
        let initial_dist = cam.goal_dist;

        gesture.handle_touch_event(touch(1, TouchPhase::Started, 100.0, 200.0), 0.0, &mut cam);
        gesture.handle_touch_event(touch(2, TouchPhase::Started, 200.0, 200.0), 0.01, &mut cam);
        // Pinch outward (fingers move apart from 100 px to 200 px => zoom in, goal_dist halves).
        gesture.handle_touch_event(touch(2, TouchPhase::Moved, 300.0, 200.0), 0.05, &mut cam);
        assert!(cam.goal_dist < initial_dist);

        assert_eq!(
            gesture.handle_touch_event(touch(1, TouchPhase::Ended, 100.0, 200.0), 0.08, &mut cam),
            None
        );
        assert_eq!(
            gesture.handle_touch_event(touch(2, TouchPhase::Ended, 300.0, 200.0), 0.09, &mut cam),
            None
        );
    }

    #[test]
    fn single_tap_and_double_tap_reset_work() {
        let mut cam = OrbitCamera::default();
        let mut gesture = TouchGestureState::default();
        cam.fly_to(Vec3::new(30.0, 12.0, 20.0), 80.0, Some(0.9));

        gesture.handle_touch_event(touch(7, TouchPhase::Started, 420.0, 180.0), 2.0, &mut cam);
        let tap = gesture.handle_touch_event(touch(7, TouchPhase::Ended, 423.0, 181.0), 2.05, &mut cam);
        assert_eq!(tap, Some(Vec2::new(423.0, 181.0)));

        // Second tap within 0.32s resets to Landscape default and consumes the tap.
        gesture.handle_touch_event(touch(8, TouchPhase::Started, 424.0, 182.0), 2.20, &mut cam);
        let second = gesture.handle_touch_event(touch(8, TouchPhase::Ended, 424.0, 182.0), 2.24, &mut cam);
        assert_eq!(second, None);
        assert_eq!(cam.goal_target, DEFAULT_TARGET);
        assert_eq!(cam.goal_dist, DEFAULT_DIST);
        assert_eq!(cam.goal_phi, DEFAULT_PHI);
    }

    #[test]
    fn canceled_touch_clears_active_slots_cleanly() {
        let mut cam = OrbitCamera::default();
        let mut gesture = TouchGestureState::default();

        gesture.handle_touch_event(touch(1, TouchPhase::Started, 10.0, 10.0), 0.0, &mut cam);
        gesture.handle_touch_event(touch(1, TouchPhase::Canceled, 10.0, 10.0), 0.1, &mut cam);
        assert_eq!(gesture.active_count(), 0);
    }
}
