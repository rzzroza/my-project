use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};

/// Canonical deterministic seed for lunar terrain, craters, and base generation.
pub const WORLD_SEED: u32 = 90_210;

/// Duration of one complete lunar day/night cycle in seconds.
pub const DAY_LEN_SECS: f64 = 240.0;

/// Thermal and performance preset tailored for Android and iOS Landscape broadcasts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PerformanceProfile {
    #[default]
    MobileBalanced,
    LiveMarathon,
}

impl PerformanceProfile {
    /// Returns the runtime performance budgets for this mobile preset.
    #[must_use]
    pub const fn budget(self) -> PerformanceBudget {
        match self {
            Self::MobileBalanced => PerformanceBudget {
                shadow_map_size: 2048,
                max_render_scale: 1.5,
                particle_pool_capacity: 1800,
                max_viewer_units: 32,
                target_fps: 60,
            },
            Self::LiveMarathon => PerformanceBudget {
                shadow_map_size: 1024,
                max_render_scale: 1.0,
                particle_pool_capacity: 1000,
                max_viewer_units: 20,
                target_fps: 30,
            },
        }
    }
}

/// Fixed resource budgets enforcing flat RAM/VRAM usage over 24-hour runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PerformanceBudget {
    pub shadow_map_size: u32,
    pub max_render_scale: f32,
    pub particle_pool_capacity: usize,
    pub max_viewer_units: usize,
    pub target_fps: u32,
}

/// Global mobile runtime configuration persisted with save state.
#[derive(Resource, Clone, Debug, Serialize, Deserialize)]
pub struct GameConfig {
    pub profile: PerformanceProfile,
    pub rebuild_cooldown_multiplier: f32,
    pub landscape_locked: bool,
    pub max_concurrent_audio_voices: usize,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            profile: PerformanceProfile::MobileBalanced,
            rebuild_cooldown_multiplier: 1.0,
            landscape_locked: true,
            max_concurrent_audio_voices: 16,
        }
    }
}

impl GameConfig {
    /// Active performance budget derived from the selected profile.
    #[must_use]
    pub const fn budget(&self) -> PerformanceBudget {
        self.profile.budget()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budgets_match_readme_spec() {
        let balanced = PerformanceProfile::MobileBalanced.budget();
        assert_eq!(balanced.shadow_map_size, 2048);
        assert_eq!(balanced.particle_pool_capacity, 1800);
        assert_eq!(balanced.max_viewer_units, 32);
        assert_eq!(balanced.target_fps, 60);

        let marathon = PerformanceProfile::LiveMarathon.budget();
        assert_eq!(marathon.shadow_map_size, 1024);
        assert_eq!(marathon.particle_pool_capacity, 1000);
        assert_eq!(marathon.max_viewer_units, 20);
        assert_eq!(marathon.target_fps, 30);
    }
}
