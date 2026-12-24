//! Canonical 60-color voxel palette (`ID 1..=60`, `0 = Air`) and material classes.

use bevy_color::{LinearRgba, Srgba};

/// Rendering material bucket for chunk sub-meshes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MatClass {
    /// Standard lit surface receiving shadows and 4-level vertex AO.
    Opaque = 0,
    /// Self-lit emissive voxel (can be toggled globally or dimmed per module).
    Emissive = 1,
    /// Semi-transparent glass (`alpha = 0.50`, `depth_write = false`).
    Glass = 2,
}

impl MatClass {
    /// Bucket index in `[0, 3)`.
    #[inline]
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Palette definition for one voxel ID.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaletteEntry {
    pub rgb: [u8; 3],
    pub dither: f32,
    pub class: MatClass,
}

const fn p(hex: u32, dither: f32, class: MatClass) -> PaletteEntry {
    PaletteEntry {
        rgb: [((hex >> 16) & 0xFF) as u8, ((hex >> 8) & 0xFF) as u8, (hex & 0xFF) as u8],
        dither,
        class,
    }
}

/// Total number of palette slots including `0 = Air`.
pub const PALETTE_LEN: usize = 61;

/// Canonical `LUNA-7` voxel palette (`0` = empty air, `1..=60` = solid/emissive/glass).
pub const PAL: [PaletteEntry; PALETTE_LEN] = [
    p(0x000000, 0.00, MatClass::Opaque),   // 0: Air
    p(0x8F8C92, 0.10, MatClass::Opaque),   // 1: REG
    p(0x6A676D, 0.10, MatClass::Opaque),   // 2: REG_D
    p(0xA9A6AB, 0.08, MatClass::Opaque),   // 3: REG_L
    p(0x57555B, 0.06, MatClass::Opaque),   // 4: ROAD
    p(0x45434A, 0.05, MatClass::Opaque),   // 5: TRK
    p(0x777379, 0.13, MatClass::Opaque),   // 6: BOULDER
    p(0x8F5A2A, 0.15, MatClass::Opaque),   // 7: WOOD
    p(0x6A4020, 0.12, MatClass::Opaque),   // 8: WOOD_D
    p(0xA86B35, 0.12, MatClass::Opaque),   // 9: WOOD_L
    p(0xE9E9EE, 0.03, MatClass::Opaque),   // 10: WHITE
    p(0xC4C9D3, 0.04, MatClass::Opaque),   // 11: PANEL
    p(0x363944, 0.05, MatClass::Opaque),   // 12: DARK
    p(0x7B8290, 0.05, MatClass::Opaque),   // 13: METAL
    p(0xB2B8C5, 0.04, MatClass::Opaque),   // 14: LMETAL
    p(0x4A7CC4, 0.05, MatClass::Opaque),   // 15: BLUE
    p(0xFF8A2A, 0.05, MatClass::Opaque),   // 16: ORANGE
    p(0xF6C93A, 0.05, MatClass::Opaque),   // 17: YELLOW
    p(0xD93B31, 0.05, MatClass::Opaque),   // 18: RED
    p(0x3FAE4C, 0.06, MatClass::Opaque),   // 19: GREEN
    p(0x35A39E, 0.05, MatClass::Opaque),   // 20: TEAL
    p(0x7A52C7, 0.05, MatClass::Opaque),   // 21: PURPLE
    p(0x1C2C66, 0.09, MatClass::Opaque),   // 22: SOLAR
    p(0x3557B4, 0.05, MatClass::Opaque),   // 23: SOLAR_L
    p(0x6D6B72, 0.05, MatClass::Opaque),   // 24: CONC
    p(0x8D8B91, 0.05, MatClass::Opaque),   // 25: CONC_L
    p(0x5B6172, 0.04, MatClass::Opaque),   // 26: PYLON
    p(0xD8DCE4, 0.03, MatClass::Opaque),   // 27: RAIL
    p(0x4A3A2A, 0.10, MatClass::Opaque),   // 28: SOIL
    p(0x4DC257, 0.12, MatClass::Opaque),   // 29: LEAF
    p(0x2F8F3A, 0.10, MatClass::Opaque),   // 30: LEAF_D
    p(0x9AA3B2, 0.04, MatClass::Opaque),   // 31: PIPE
    p(0x9A5A34, 0.10, MatClass::Opaque),   // 32: RUST
    p(0xFFFFFF, 0.00, MatClass::Emissive), // 33: LWHITE
    p(0xFFD99A, 0.00, MatClass::Emissive), // 34: LWARM
    p(0x63D8FF, 0.00, MatClass::Emissive), // 35: LBLUE
    p(0xFF4040, 0.00, MatClass::Emissive), // 36: LRED
    p(0x5CFF7F, 0.00, MatClass::Emissive), // 37: LGREEN
    p(0x2EF1E0, 0.00, MatClass::Emissive), // 38: LCYAN
    p(0xFF5CE6, 0.00, MatClass::Emissive), // 39: LMAG
    p(0xFFE066, 0.00, MatClass::Emissive), // 40: LYELLOW
    p(0xFF9A3C, 0.00, MatClass::Emissive), // 41: LORANGE
    p(0x2A63FF, 0.00, MatClass::Emissive), // 42: LBLUE_D
    p(0xFFC040, 0.00, MatClass::Emissive), // 43: VISOR
    p(0x9FDCFF, 0.02, MatClass::Glass),    // 44: GLASS
    p(0xB7F0C4, 0.02, MatClass::Glass),    // 45: GGLASS
    p(0x2B63C9, 0.05, MatClass::Opaque),   // 46: OCEAN
    p(0x4AA650, 0.08, MatClass::Opaque),   // 47: LAND
    p(0x2F7A3A, 0.06, MatClass::Opaque),   // 48: LAND_D
    p(0xF3F6FF, 0.03, MatClass::Opaque),   // 49: CLOUD
    p(0xE6F2FF, 0.02, MatClass::Opaque),   // 50: ICE
    p(0xC9B56A, 0.08, MatClass::Opaque),   // 51: DESERT
    p(0x24262E, 0.12, MatClass::Opaque),   // 52: RUBBLE_CHAR
    p(0x2B1D26, 0.06, MatClass::Opaque),   // 53: ENEMY_ARMOR
    p(0xB8222A, 0.05, MatClass::Opaque),   // 54: ENEMY_RED
    p(0x483862, 0.05, MatClass::Opaque),   // 55: UFO_HULL
    p(0xB84DFF, 0.00, MatClass::Emissive), // 56: UFO_GLOW
    p(0xFF2442, 0.00, MatClass::Emissive), // 57: ENEMY_VISOR
    p(0x38FFBE, 0.00, MatClass::Emissive), // 58: ALLY_GLOW
    p(0xFFB82E, 0.04, MatClass::Opaque),   // 59: BUILDER_VEST
    p(0xD8FBFF, 0.00, MatClass::Emissive), // 60: WELD_ARC
];

/// Named palette constants matching `README.md` Section 5.4.
pub mod id {
    pub const AIR: u8 = 0;
    pub const REG: u8 = 1;
    pub const REG_D: u8 = 2;
    pub const REG_L: u8 = 3;
    pub const ROAD: u8 = 4;
    pub const TRK: u8 = 5;
    pub const BOULDER: u8 = 6;
    pub const WOOD: u8 = 7;
    pub const WOOD_D: u8 = 8;
    pub const WOOD_L: u8 = 9;
    pub const WHITE: u8 = 10;
    pub const PANEL: u8 = 11;
    pub const DARK: u8 = 12;
    pub const METAL: u8 = 13;
    pub const LMETAL: u8 = 14;
    pub const BLUE: u8 = 15;
    pub const ORANGE: u8 = 16;
    pub const YELLOW: u8 = 17;
    pub const RED: u8 = 18;
    pub const GREEN: u8 = 19;
    pub const TEAL: u8 = 20;
    pub const PURPLE: u8 = 21;
    pub const SOLAR: u8 = 22;
    pub const SOLAR_L: u8 = 23;
    pub const CONC: u8 = 24;
    pub const CONC_L: u8 = 25;
    pub const PYLON: u8 = 26;
    pub const RAIL: u8 = 27;
    pub const SOIL: u8 = 28;
    pub const LEAF: u8 = 29;
    pub const LEAF_D: u8 = 30;
    pub const PIPE: u8 = 31;
    pub const RUST: u8 = 32;
    pub const LWHITE: u8 = 33;
    pub const LWARM: u8 = 34;
    pub const LBLUE: u8 = 35;
    pub const LRED: u8 = 36;
    pub const LGREEN: u8 = 37;
    pub const LCYAN: u8 = 38;
    pub const LMAG: u8 = 39;
    pub const LYELLOW: u8 = 40;
    pub const LORANGE: u8 = 41;
    pub const LBLUE_D: u8 = 42;
    pub const VISOR: u8 = 43;
    pub const GLASS: u8 = 44;
    pub const GGLASS: u8 = 45;
    pub const OCEAN: u8 = 46;
    pub const LAND: u8 = 47;
    pub const LAND_D: u8 = 48;
    pub const CLOUD: u8 = 49;
    pub const ICE: u8 = 50;
    pub const DESERT: u8 = 51;
    pub const RUBBLE_CHAR: u8 = 52;
    pub const ENEMY_ARMOR: u8 = 53;
    pub const ENEMY_RED: u8 = 54;
    pub const UFO_HULL: u8 = 55;
    pub const UFO_GLOW: u8 = 56;
    pub const ENEMY_VISOR: u8 = 57;
    pub const ALLY_GLOW: u8 = 58;
    pub const BUILDER_VEST: u8 = 59;
    pub const WELD_ARC: u8 = 60;
}

/// Safe palette lookup; out-of-range IDs safely fall back to `Air` (`PAL[0]`).
#[inline]
#[must_use]
pub fn entry(voxel_id: u8) -> PaletteEntry {
    PAL.get(voxel_id as usize).copied().unwrap_or(PAL[0])
}

/// Converts a palette entry + brightness factor (`dither * shade * ao`) to linear RGBA `[f32; 4]`.
#[inline]
#[must_use]
pub fn to_linear_rgba(palette: PaletteEntry, brightness: f32) -> [f32; 4] {
    let r = ((palette.rgb[0] as f32 * brightness).clamp(0.0, 255.0)) / 255.0;
    let g = ((palette.rgb[1] as f32 * brightness).clamp(0.0, 255.0)) / 255.0;
    let b = ((palette.rgb[2] as f32 * brightness).clamp(0.0, 255.0)) / 255.0;
    let alpha = if palette.class == MatClass::Glass { 0.50 } else { 1.0 };
    let lin = LinearRgba::from(Srgba::new(r, g, b, alpha));
    [lin.red, lin.green, lin.blue, lin.alpha]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_table_is_complete_and_safe() {
        assert_eq!(PAL.len(), 61);
        assert_eq!(entry(id::REG).rgb, [0x8F, 0x8C, 0x92]);
        assert_eq!(entry(id::LBLUE).class, MatClass::Emissive);
        assert_eq!(entry(id::GLASS).class, MatClass::Glass);
        assert_eq!(entry(id::WELD_ARC).rgb, [0xD8, 0xFB, 0xFF]);
        assert_eq!(entry(255).rgb, [0, 0, 0]);
    }

    #[test]
    fn glass_alpha_is_half_and_opaque_is_one() {
        let g = to_linear_rgba(entry(id::GLASS), 1.0);
        let o = to_linear_rgba(entry(id::WHITE), 1.0);
        assert!((g[3] - 0.5).abs() < 1e-6);
        assert!((o[3] - 1.0).abs() < 1e-6);
    }
}
