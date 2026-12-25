//! LUNA-7 — Pure Rust procedural voxel moon base live game for Android & iOS (Landscape).

pub mod config;
pub mod interaction;
pub mod math;
pub mod voxel;

use bevy_app::prelude::*;
use interaction::camera::{
    CameraTapEvent, OrbitCamera, TouchGestureState, process_touch_camera_input,
    update_orbit_camera_transform,
};

/// Core simulation, configuration, and Landscape camera plugin shared by tests and the mobile app.
pub struct Luna7CorePlugin;

impl Plugin for Luna7CorePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<config::GameConfig>()
            .init_resource::<OrbitCamera>()
            .init_resource::<TouchGestureState>()
            .add_message::<CameraTapEvent>()
            .add_systems(
                Update,
                (process_touch_camera_input, update_orbit_camera_transform).chain(),
            );
    }
}

/// Mobile entry point for Android (`GameActivity`) and iOS (`staticlib`).
#[cfg(feature = "mobile_app")]
#[bevy::prelude::bevy_main]
pub fn main() {
    use bevy::prelude::*;

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "LUNA-7".into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(Luna7CorePlugin)
        .add_systems(Startup, interaction::camera::setup_landscape_camera)
        .run();
}

/// C-ABI entry hook invoked from the iOS Swift/UIKit launcher in Tahap 6.
#[cfg(all(feature = "mobile_app", target_os = "ios"))]
#[unsafe(no_mangle)]
pub extern "C" fn luna7_ios_main() {
    main();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_ecs::message::{MessageCursor, Messages};
    use bevy_input::{
        InputPlugin,
        touch::{TouchInput, TouchPhase},
    };
    use bevy_math::Vec2;
    use bevy_time::TimePlugin;
    use bevy_transform::components::Transform;
    use interaction::camera::{DEFAULT_DIST, MainOrbitCamera};

    #[test]
    fn headless_core_plugin_processes_touch_and_updates_camera_transform() {
        let mut app = App::new();
        app.add_plugins((TimePlugin, InputPlugin, Luna7CorePlugin));
        let cam_entity = app
            .world_mut()
            .spawn((Transform::default(), MainOrbitCamera))
            .id();

        app.update();
        let initial_tf = *app.world().get::<Transform>(cam_entity).unwrap();
        assert!(initial_tf.translation.length() > 10.0);

        // Emit a clean short tap and verify CameraTapEvent arrives.
        {
            let mut touches = app.world_mut().resource_mut::<Messages<TouchInput>>();
            touches.write(TouchInput {
                phase: TouchPhase::Started,
                position: Vec2::new(320.0, 240.0),
                window: cam_entity,
                force: None,
                id: 1,
            });
            touches.write(TouchInput {
                phase: TouchPhase::Ended,
                position: Vec2::new(321.0, 241.0),
                window: cam_entity,
                force: None,
                id: 1,
            });
        }
        app.update();

        let taps = app.world().resource::<Messages<CameraTapEvent>>();
        let mut cursor = MessageCursor::default();
        let emitted: Vec<Vec2> = cursor.read(taps).map(|e| e.position).collect();
        assert_eq!(emitted, vec![Vec2::new(321.0, 241.0)]);

        let cam = app.world().resource::<OrbitCamera>();
        assert_eq!(cam.goal_dist, DEFAULT_DIST);
    }
}
