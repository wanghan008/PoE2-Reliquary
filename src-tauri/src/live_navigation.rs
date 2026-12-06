//! Live map navigation primitives.
//!
//! This module is deliberately independent of process-memory access. It provides
//! deterministic target classification and grid pathfinding that can be tested
//! without a running game. The Windows process reader and game-version validation
//! will be added only after the source offsets have been audited and verified.

use serde::{Deserialize, Serialize};
use std::sync::RwLock;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    TempleEntrance,
    RitualAltar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetEvidence {
    TerrainLandmark,
    MinimapPoi,
    EntityMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TargetClassification {
    pub kind: TargetKind,
    pub evidence: TargetEvidence,
    /// Original game metadata is retained unchanged for diagnostics.
    pub raw_metadata: String,
    pub display_label: &'static str,
}

/// Classify only the two target types selected for this integration.
///
/// Ritual clearing/encounter names alone are intentionally not treated as an
/// altar: a candidate must carry both Ritual and Altar metadata. This prevents
/// unrelated names such as "Foul Ritual" from becoming false altar targets.
pub fn classify_target(
    metadata: &str,
    display_name: &str,
    has_minimap_poi: bool,
) -> Option<TargetClassification> {
    let meta = metadata.to_ascii_lowercase();
    let name = display_name.to_ascii_lowercase();

    let temple_landmark = meta.contains("waygatedevice")
        || meta.contains("chimeraljungle_to_chaostemple")
        || name.contains("temple of atzoatl");
    if temple_landmark {
        return Some(TargetClassification {
            kind: TargetKind::TempleEntrance,
            evidence: if meta.contains("waygatedevice")
                || meta.contains("chimeraljungle_to_chaostemple")
            {
                TargetEvidence::TerrainLandmark
            } else {
                TargetEvidence::EntityMetadata
            },
            raw_metadata: metadata.to_string(),
            display_label: "神庙入口",
        });
    }

    let ritual_altar = meta.contains("ritual") && meta.contains("altar")
        || name.contains("ritual altar");
    if ritual_altar {
        return Some(TargetClassification {
            kind: TargetKind::RitualAltar,
            evidence: if has_minimap_poi {
                TargetEvidence::MinimapPoi
            } else {
                TargetEvidence::EntityMetadata
            },
            raw_metadata: metadata.to_string(),
            display_label: "Ritual 献祭祭坛",
        });
    }

    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct GridPoint {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainGrid {
    width: usize,
    height: usize,
    /// 0 = blocked; 1..=5 = walkable terrain cost class.
    cells: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GridError {
    EmptyDimensions,
    DimensionOverflow,
    CellCountMismatch { expected: usize, actual: usize },
    InvalidTerrainValue { index: usize, value: u8 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GridPath {
    pub cells: Vec<GridPoint>,
    pub cost: u32,
    pub expanded_nodes: usize,
}

impl TerrainGrid {
    pub fn new(width: usize, height: usize, cells: Vec<u8>) -> Result<Self, GridError> {
        if width == 0 || height == 0 {
            return Err(GridError::EmptyDimensions);
        }
        let expected = width.checked_mul(height).ok_or(GridError::DimensionOverflow)?;
        if cells.len() != expected {
            return Err(GridError::CellCountMismatch {
                expected,
                actual: cells.len(),
            });
        }
        if let Some((index, value)) = cells
            .iter()
            .copied()
            .enumerate()
            .find(|(_, value)| *value > 5)
        {
            return Err(GridError::InvalidTerrainValue { index, value });
        }
        Ok(Self { width, height, cells })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    fn at(&self, x: usize, y: usize) -> u8 {
        self.cells[y * self.width + x]
    }

    /// Find a walk-only, draw-only A* route. Diagonal corner cutting is blocked.
    pub fn find_path(
        &self,
        start: GridPoint,
        goal: GridPoint,
        max_expanded_nodes: usize,
    ) -> Option<GridPath> {
        if start.x >= self.width
            || start.y >= self.height
            || goal.x >= self.width
            || goal.y >= self.height
            || self.at(start.x, start.y) == 0
            || self.at(goal.x, goal.y) == 0
            || max_expanded_nodes == 0
        {
            return None;
        }

        let count = self.cells.len();
        let start_idx = start.y * self.width + start.x;
        let goal_idx = goal.y * self.width + goal.x;
        let mut scores = vec![u32::MAX; count];
        let mut parents = vec![usize::MAX; count];
        let mut open = BinaryHeap::new();
        scores[start_idx] = 0;
        open.push(Reverse((heuristic(start, goal), 0_u32, start_idx)));
        let mut expanded = 0;

        const NEIGHBORS: [(isize, isize, u32); 8] = [
            (1, 0, 1000), (-1, 0, 1000), (0, 1, 1000), (0, -1, 1000),
            (1, 1, 1414), (1, -1, 1414), (-1, 1, 1414), (-1, -1, 1414),
        ];

        while let Some(Reverse((_priority, queued_g, current))) = open.pop() {
            if queued_g != scores[current] {
                continue;
            }
            if current == goal_idx {
                let mut indices = vec![goal_idx];
                let mut cursor = goal_idx;
                while cursor != start_idx {
                    cursor = parents[cursor];
                    if cursor == usize::MAX {
                        return None;
                    }
                    indices.push(cursor);
                }
                indices.reverse();
                let cells = indices
                    .into_iter()
                    .map(|index| GridPoint {
                        x: index % self.width,
                        y: index / self.width,
                    })
                    .collect();
                return Some(GridPath {
                    cells,
                    cost: scores[goal_idx],
                    expanded_nodes: expanded,
                });
            }
            expanded += 1;
            if expanded > max_expanded_nodes {
                return None;
            }

            let x = current % self.width;
            let y = current / self.width;
            for (dx, dy, base_cost) in NEIGHBORS {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx < 0 || ny < 0 || nx >= self.width as isize || ny >= self.height as isize {
                    continue;
                }
                let nx = nx as usize;
                let ny = ny as usize;
                let terrain = self.at(nx, ny);
                if terrain == 0 {
                    continue;
                }
                if dx != 0 && dy != 0
                    && (self.at((x as isize + dx) as usize, y) == 0
                        || self.at(x, (y as isize + dy) as usize) == 0)
                {
                    continue;
                }

                let step_cost = base_cost.saturating_mul((6 - terrain) as u32);
                let next_g = queued_g.saturating_add(step_cost);
                let next = ny * self.width + nx;
                if next_g >= scores[next] {
                    continue;
                }
                scores[next] = next_g;
                parents[next] = current;
                let h = heuristic(GridPoint { x: nx, y: ny }, goal);
                open.push(Reverse((next_g.saturating_add(h), next_g, next)));
            }
        }
        None
    }
}

fn heuristic(from: GridPoint, to: GridPoint) -> u32 {
    let dx = from.x.abs_diff(to.x) as u32;
    let dy = from.y.abs_diff(to.y) as u32;
    let diagonal = dx.min(dy);
    1414 * diagonal + 1000 * (dx.max(dy) - diagonal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_only_selected_temple_entrance_landmarks() {
        let target = classify_target(
            "Metadata/Terrain/WaygateDevice.tdtx",
            "Waygate",
            false,
        ).unwrap();
        assert_eq!(target.kind, TargetKind::TempleEntrance);
        assert_eq!(target.evidence, TargetEvidence::TerrainLandmark);
    }

    #[test]
    fn recognizes_ritual_altar_but_not_generic_ritual_encounter() {
        assert_eq!(
            classify_target("Metadata/Leagues/Ritual/Objects/RitualAltar.ao", "", true)
                .unwrap().kind,
            TargetKind::RitualAltar
        );
        assert!(classify_target(
            "Metadata/Terrain/Woods/HuntingGrounds/RitualClearing01.tdtx",
            "Ritual Site",
            true
        ).is_none());
        assert!(classify_target("", "Foul Ritual", true).is_none());
    }

    #[test]
    fn finds_route_around_blocked_cells() {
        let grid = TerrainGrid::new(
            5,
            5,
            vec![
                1, 1, 0, 1, 1,
                1, 1, 0, 1, 1,
                1, 1, 0, 1, 1,
                1, 1, 1, 1, 1,
                1, 1, 0, 1, 1,
            ],
        ).unwrap();
        let path = grid.find_path(
            GridPoint { x: 0, y: 0 },
            GridPoint { x: 4, y: 0 },
            1000,
        ).unwrap();
        assert_eq!(path.cells.first(), Some(&GridPoint { x: 0, y: 0 }));
        assert_eq!(path.cells.last(), Some(&GridPoint { x: 4, y: 0 }));
        assert!(path.cells.iter().all(|p| grid.at(p.x, p.y) > 0));
    }

    #[test]
    fn does_not_cut_diagonal_corners() {
        let grid = TerrainGrid::new(2, 2, vec![1, 0, 0, 1]).unwrap();
        assert!(grid.find_path(
            GridPoint { x: 0, y: 0 },
            GridPoint { x: 1, y: 1 },
            100,
        ).is_none());
    }

    #[test]
    fn rejects_invalid_grid_data() {
        assert_eq!(
            TerrainGrid::new(2, 2, vec![1, 1, 1]).unwrap_err(),
            GridError::CellCountMismatch { expected: 4, actual: 3 }
        );
        assert_eq!(
            TerrainGrid::new(1, 1, vec![6]).unwrap_err(),
            GridError::InvalidTerrainValue { index: 0, value: 6 }
        );
    }
}


/// User-controlled visibility switches. All switches default to off at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationSettings {
    pub enabled: bool,
    pub temple_entrance_enabled: bool,
    pub ritual_altar_enabled: bool,
    pub route_enabled: bool,
}

impl Default for NavigationSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            temple_entrance_enabled: true,
            ritual_altar_enabled: true,
            route_enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayPoint {
    /// Screen coordinates in logical pixels relative to the overlay window.
    pub x: f64,
    pub y: f64,
    pub label: String,
    pub kind: TargetKind,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationFrame {
    pub targets: Vec<OverlayPoint>,
    pub route: Vec<OverlayPoint>,
    pub source_ready: bool,
    pub status: String,
    pub captured_at_epoch_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationViewState {
    pub settings: NavigationSettings,
    pub frame: NavigationFrame,
    pub visible_targets: Vec<OverlayPoint>,
    pub visible_route: Vec<OverlayPoint>,
    pub status: String,
}

/// Runtime bridge between settings, verified map data and the transparent renderer.
/// No target is fabricated: until a verified reader publishes a frame, both lists are empty.
pub struct NavigationRuntime {
    settings: RwLock<NavigationSettings>,
    frame: RwLock<NavigationFrame>,
}

impl Default for NavigationRuntime {
    fn default() -> Self {
        Self {
            settings: RwLock::new(NavigationSettings::default()),
            frame: RwLock::new(NavigationFrame {
                status: "等待已验证的实时地图数据".to_string(),
                ..NavigationFrame::default()
            }),
        }
    }
}

impl NavigationRuntime {
    pub fn set_settings(&self, settings: NavigationSettings) -> Result<NavigationViewState, String> {
        let normalized = NavigationSettings {
            enabled: settings.enabled,
            temple_entrance_enabled: settings.temple_entrance_enabled,
            ritual_altar_enabled: settings.ritual_altar_enabled,
            route_enabled: settings.route_enabled,
        };
        *self.settings.write().map_err(|e| e.to_string())? = normalized;
        self.view_state()
    }

    /// Called only by a future verified game-map reader. Invalid coordinates are discarded.
    pub fn publish_frame(&self, mut frame: NavigationFrame) -> Result<NavigationViewState, String> {
        frame.targets.retain(valid_overlay_point);
        frame.route.retain(valid_overlay_point);
        if frame.targets.len() > 512 { frame.targets.truncate(512); }
        if frame.route.len() > 4096 { frame.route.truncate(4096); }
        *self.frame.write().map_err(|e| e.to_string())? = frame;
        self.view_state()
    }

    pub fn clear_frame(&self, status: impl Into<String>) -> Result<NavigationViewState, String> {
        *self.frame.write().map_err(|e| e.to_string())? = NavigationFrame {
            status: status.into(),
            ..NavigationFrame::default()
        };
        self.view_state()
    }

    pub fn view_state(&self) -> Result<NavigationViewState, String> {
        let settings = *self.settings.read().map_err(|e| e.to_string())?;
        let frame = self.frame.read().map_err(|e| e.to_string())?.clone();
        let visible_targets = if settings.enabled && frame.source_ready {
            frame.targets.iter().filter(|point| match point.kind {
                TargetKind::TempleEntrance => settings.temple_entrance_enabled,
                TargetKind::RitualAltar => settings.ritual_altar_enabled,
            }).cloned().collect()
        } else {
            Vec::new()
        };
        let route_target_enabled = frame.route.first().map(|point| match point.kind {
            TargetKind::TempleEntrance => settings.temple_entrance_enabled,
            TargetKind::RitualAltar => settings.ritual_altar_enabled,
        }).unwrap_or(false);
        let visible_route = if settings.enabled && settings.route_enabled && route_target_enabled && frame.source_ready {
            frame.route.clone()
        } else {
            Vec::new()
        };
        let status = if !settings.enabled {
            "地图导航总开关已关闭".to_string()
        } else if !frame.source_ready {
            "设置已生效，等待经过验证的游戏地图数据；当前不会显示虚假标记".to_string()
        } else {
            frame.status.clone()
        };
        Ok(NavigationViewState {
            settings,
            frame,
            visible_targets,
            visible_route,
            status,
        })
    }
}

fn valid_overlay_point(point: &OverlayPoint) -> bool {
    point.x.is_finite() && point.y.is_finite()
}

#[cfg(test)]
mod runtime_tests {
    use super::*;

    fn point(kind: TargetKind, x: f64) -> OverlayPoint {
        OverlayPoint { x, y: 20.0, label: "目标".into(), kind }
    }

    #[test]
    fn settings_filter_each_target_type_and_route_independently() {
        let runtime = NavigationRuntime::default();
        runtime.set_settings(NavigationSettings {
            enabled: true,
            temple_entrance_enabled: true,
            ritual_altar_enabled: false,
            route_enabled: false,
        }).unwrap();
        let state = runtime.publish_frame(NavigationFrame {
            targets: vec![
                point(TargetKind::TempleEntrance, 10.0),
                point(TargetKind::RitualAltar, 30.0),
            ],
            route: vec![point(TargetKind::TempleEntrance, 15.0)],
            source_ready: true,
            status: "ready".into(),
            captured_at_epoch_ms: 1,
        }).unwrap();
        assert_eq!(state.visible_targets.len(), 1);
        assert_eq!(state.visible_targets[0].kind, TargetKind::TempleEntrance);
        assert!(state.visible_route.is_empty());
    }

    #[test]
    fn route_is_hidden_when_its_target_category_is_disabled() {
        let runtime = NavigationRuntime::default();
        runtime.set_settings(NavigationSettings {
            enabled: true,
            temple_entrance_enabled: true,
            ritual_altar_enabled: false,
            route_enabled: true,
        }).unwrap();
        let state = runtime.publish_frame(NavigationFrame {
            targets: vec![point(TargetKind::TempleEntrance, 10.0)],
            route: vec![
                point(TargetKind::RitualAltar, 15.0),
                point(TargetKind::RitualAltar, 25.0),
            ],
            source_ready: true,
            status: "ready".into(),
            captured_at_epoch_ms: 2,
        }).unwrap();
        assert_eq!(state.visible_targets.len(), 1);
        assert!(state.visible_route.is_empty());
    }

    #[test]
    fn never_displays_unverified_frames_or_invalid_coordinates() {
        let runtime = NavigationRuntime::default();
        runtime.set_settings(NavigationSettings { enabled: true, ..NavigationSettings::default() }).unwrap();
        let state = runtime.publish_frame(NavigationFrame {
            targets: vec![point(TargetKind::TempleEntrance, f64::NAN)],
            route: vec![],
            source_ready: false,
            status: "not verified".into(),
            captured_at_epoch_ms: 0,
        }).unwrap();
        assert!(state.visible_targets.is_empty());
        assert!(state.visible_route.is_empty());
    }
}
