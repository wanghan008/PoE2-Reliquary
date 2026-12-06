//! Live map navigation primitives.
//!
//! This module is deliberately independent of process-memory access. It provides
//! deterministic target classification and grid pathfinding that can be tested
//! without a running game. The Windows process reader and game-version validation
//! will be added only after the source offsets have been audited and verified.

use serde::Serialize;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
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
