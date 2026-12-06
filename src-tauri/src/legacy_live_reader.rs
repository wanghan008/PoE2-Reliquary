//! Compatibility profile and decoders based on poe2radar2's legacy PoE2 reader.
//!
//! IMPORTANT: this is a deliberately explicit legacy profile, not a claim that these
//! offsets match the user's installed client. Runtime attachment must remain opt-in and
//! fail closed when the AOB signature is absent/ambiguous or any structure is implausible.
//! The source profile was audited from poe2radar2 Game/Poe2Offsets.cs and Poe2Live.cs.

use serde::Serialize;

pub const PROFILE_ID: &str = "poe2radar2-legacy-2026-09-05";
pub const WORLD_TO_GRID: f32 = 250.0 / 23.0;
pub const TILE_GRID_CELLS: usize = 23;
pub const MAX_TERRAIN_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_TERRAIN_SIDE: usize = 65_536;

/// Legacy offsets copied as a named profile so future updates do not silently mutate them.
pub mod offsets {
    pub const GAME_STATE_CURRENT_STATE_PTR: usize = 0x08;
    pub const GAME_STATE_STATES: usize = 0x48;
    pub const GAME_STATE_SLOT_STRIDE: usize = 0x10;
    pub const GAME_STATE_SLOT_COUNT: usize = 12;

    pub const IN_GAME_AREA_INSTANCE: usize = 0x2A0;
    pub const IN_GAME_CAMERA: usize = 0x378;

    pub const AREA_INFO_PTR: usize = 0x098;
    pub const AREA_LOCAL_PLAYER: usize = 0x5D0;
    pub const AREA_AWAKE_ENTITIES: usize = 0x6F0;
    pub const AREA_TERRAIN: usize = 0x8D0;

    pub const ENTITY_DETAILS_PTR: usize = 0x08;
    pub const ENTITY_COMPONENT_LIST: usize = 0x10;
    pub const ENTITY_DETAILS_LOOKUP_PTR: usize = 0x28;
    pub const LOOKUP_BUCKET: usize = 0x28;
    pub const LOOKUP_ENTRY_STRIDE: usize = 0x10;

    pub const RENDER_WORLD_POSITION: usize = 0x138;
    pub const TERRAIN_GRID_WALKABLE: usize = 0xD0;
    pub const TERRAIN_BYTES_PER_ROW: usize = 0x130;
    pub const TERRAIN_TOTAL_TILES: usize = 0x18;
    pub const TERRAIN_TILE_DETAILS: usize = 0x28;
    pub const TILE_STRUCTURE_SIZE: usize = 0x38;
    pub const TILE_TGT_FILE_PTR: usize = 0x08;
    pub const TGT_PATH: usize = 0x08;
}

/// GameHelper2/Radar 2026-09 GameStates signature. The displacement bytes are wildcards.
/// A match must be unique before its RIP-relative slot can be trusted.
pub const GAME_STATE_PATTERN: [Option<u8>; 31] = [
    Some(0x48), Some(0x39), Some(0x2D), None, None, None, None,
    Some(0x0F), Some(0x85), None, None, None, None,
    Some(0xB9), None, None, None, None,
    Some(0xE8), None, None, None, None,
    Some(0x48), Some(0x8B), Some(0xF8),
    Some(0x48), Some(0x89), Some(0x44), Some(0x24), Some(0x50),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegacyReaderError {
    EmptyTerrain,
    InvalidBytesPerRow,
    TerrainSizeMismatch,
    TerrainTooLarge,
    InvalidTerrainDimensions,
    InvalidWorldCoordinate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedTerrain {
    pub width: usize,
    pub height: usize,
    /// 0 = blocked, 1 = walkable, row-major.
    pub walkable: Vec<u8>,
}

/// Decode Radar's packed terrain format: two 4-bit cells per byte, low nibble first.
/// A cell is walkable when its nibble is non-zero.
pub fn decode_packed_terrain(
    bytes_per_row: usize,
    raw: &[u8],
) -> Result<DecodedTerrain, LegacyReaderError> {
    if bytes_per_row == 0 || bytes_per_row > 32_768 {
        return Err(LegacyReaderError::InvalidBytesPerRow);
    }
    if raw.is_empty() {
        return Err(LegacyReaderError::EmptyTerrain);
    }
    if raw.len() > MAX_TERRAIN_BYTES {
        return Err(LegacyReaderError::TerrainTooLarge);
    }
    if raw.len() % bytes_per_row != 0 {
        return Err(LegacyReaderError::TerrainSizeMismatch);
    }

    let height = raw.len() / bytes_per_row;
    let width = bytes_per_row.checked_mul(2).ok_or(LegacyReaderError::InvalidTerrainDimensions)?;
    if width == 0 || height == 0 || width > MAX_TERRAIN_SIDE || height > MAX_TERRAIN_SIDE {
        return Err(LegacyReaderError::InvalidTerrainDimensions);
    }

    let cell_count = width.checked_mul(height).ok_or(LegacyReaderError::InvalidTerrainDimensions)?;
    let mut walkable = Vec::with_capacity(cell_count);
    for byte in raw {
        walkable.push(u8::from((byte & 0x0F) != 0));
        walkable.push(u8::from((byte >> 4) != 0));
    }
    Ok(DecodedTerrain { width, height, walkable })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPosition {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridPosition {
    pub x: f32,
    pub y: f32,
}

pub fn world_to_grid(world: WorldPosition) -> Result<GridPosition, LegacyReaderError> {
    if !world.x.is_finite() || !world.y.is_finite() || !world.z.is_finite() {
        return Err(LegacyReaderError::InvalidWorldCoordinate);
    }
    Ok(GridPosition {
        x: world.x / WORLD_TO_GRID,
        y: world.y / WORLD_TO_GRID,
    })
}

/// Radar's isometric map projection. Coordinates are relative to the overlay's client-area
/// map center; map_scale must be calibrated from the actual game window/map zoom.
pub fn grid_to_overlay(
    target: GridPosition,
    player: GridPosition,
    map_center_x: f64,
    map_center_y: f64,
    map_scale: f64,
) -> Option<(f64, f64)> {
    if !target.x.is_finite() || !target.y.is_finite()
        || !player.x.is_finite() || !player.y.is_finite()
        || !map_center_x.is_finite() || !map_center_y.is_finite()
        || !map_scale.is_finite() || map_scale <= 0.0
    {
        return None;
    }
    let angle = 38.7_f64.to_radians();
    let dx = target.x as f64 - player.x as f64;
    let dy = target.y as f64 - player.y as f64;
    let x = map_center_x + map_scale * (dx - dy) * angle.cos();
    let y = map_center_y - map_scale * (dx + dy) * angle.sin();
    (x.is_finite() && y.is_finite()).then_some((x, y))
}

/// Project a game-world coordinate with the same row-major Camera matrix math used by
/// poe2radar2's overlay. Width/height must be the actual game client viewport in logical pixels.
/// The caller must also align the transparent overlay window to that same client rectangle.
pub fn world_to_screen(
    world: WorldPosition,
    matrix: [f32; 16],
    viewport_width: f64,
    viewport_height: f64,
) -> Option<(f64, f64)> {
    if !world.x.is_finite() || !world.y.is_finite() || !world.z.is_finite()
        || !viewport_width.is_finite() || !viewport_height.is_finite()
        || viewport_width <= 0.0 || viewport_height <= 0.0
        || matrix.iter().any(|value| !value.is_finite())
    {
        return None;
    }
    // Same row-major transform as Radar OverlayRenderer.DrawNameplates:
    // clip = world * M; divide x/y by w; map NDC [-1,1] to client pixels.
    let x = world.x * matrix[0] + world.y * matrix[4] + world.z * matrix[8] + matrix[12];
    let y = world.x * matrix[1] + world.y * matrix[5] + world.z * matrix[9] + matrix[13];
    let w = world.x * matrix[3] + world.y * matrix[7] + world.z * matrix[11] + matrix[15];
    if !w.is_finite() || w <= 0.0001 { return None; }
    let sx = (x / w / 2.0 + 0.5) as f64 * viewport_width;
    let sy = (0.5 - y / w / 2.0) as f64 * viewport_height;
    if sx.is_finite() && sy.is_finite() && sx >= 0.0 && sx <= viewport_width && sy >= 0.0 && sy <= viewport_height {
        Some((sx, sy))
    } else {
        None
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyReaderDiagnostics {
    pub profile_id: &'static str,
    pub mode: &'static str,
    pub attached: bool,
    pub root_resolved: bool,
    pub player_position_ready: bool,
    pub terrain_ready: bool,
    pub entity_scan_ready: bool,
    pub projection_calibrated: bool,
    pub status: String,
}

impl Default for LegacyReaderDiagnostics {
    fn default() -> Self {
        Self {
            profile_id: PROFILE_ID,
            mode: "legacy_compatibility_diagnostic",
            attached: false,
            root_resolved: false,
            player_position_ready: false,
            terrain_ready: false,
            entity_scan_ready: false,
            projection_calibrated: false,
            status: "旧版偏移配置已载入；等待只读进程读取器和实机校验".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_low_nibble_then_high_nibble() {
        let terrain = decode_packed_terrain(2, &[0x10, 0x02]).unwrap();
        assert_eq!(terrain.width, 4);
        assert_eq!(terrain.height, 1);
        assert_eq!(terrain.walkable, vec![0, 1, 1, 0]);
    }

    #[test]
    fn rejects_partial_rows_and_oversized_terrain() {
        assert_eq!(decode_packed_terrain(3, &[1, 2]).unwrap_err(), LegacyReaderError::TerrainSizeMismatch);
        let huge = vec![0; MAX_TERRAIN_BYTES + 1];
        assert_eq!(decode_packed_terrain(1, &huge).unwrap_err(), LegacyReaderError::TerrainTooLarge);
    }

    #[test]
    fn world_to_grid_uses_radar_ratio() {
        let p = world_to_grid(WorldPosition { x: WORLD_TO_GRID * 23.0, y: 0.0, z: 0.0 }).unwrap();
        assert!((p.x - 23.0).abs() < 0.001);
    }

    #[test]
    fn camera_projection_matches_radar_clip_space_mapping() {
        let identity = [
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ];
        assert_eq!(
            world_to_screen(WorldPosition { x: 0.0, y: 0.0, z: 0.0 }, identity, 1920.0, 1080.0),
            Some((960.0, 540.0))
        );
        assert!(world_to_screen(WorldPosition { x: 0.0, y: 0.0, z: 0.0 }, identity, 0.0, 1080.0).is_none());
        assert!(world_to_screen(WorldPosition { x: 2.0, y: 0.0, z: 0.0 }, identity, 1920.0, 1080.0).is_none());
    }

    #[test]
    fn projection_rejects_invalid_scale_and_projects_relative_to_player() {
        assert!(grid_to_overlay(
            GridPosition { x: 1.0, y: 1.0 },
            GridPosition { x: 1.0, y: 1.0 },
            100.0, 100.0, 2.0
        ).unwrap() == (100.0, 100.0));
        assert!(grid_to_overlay(
            GridPosition { x: 2.0, y: 2.0 },
            GridPosition { x: 1.0, y: 1.0 },
            100.0, 100.0, 0.0
        ).is_none());
    }
}
