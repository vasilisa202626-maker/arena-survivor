//! Uniform grid for broad-phase collision queries.
//!
//! Bullets and enemies are put into cells of a fixed size; a circle query only
//! visits the cells it touches, not the whole world. That is what keeps the
//! survivor arena at 60 fps with hundreds of entities.

use std::collections::HashMap;

use crate::ecs::Entity;
use crate::math::Vec2;

/// Верхняя граница пустых бакетов, которые `clear` держит для переиспользования.
const MAX_KEPT_CELLS: usize = 4096;

#[derive(Debug, Clone)]
pub struct SpatialHash {
    cell: f32,
    cells: HashMap<(i32, i32), Vec<Entity>>,
}

impl SpatialHash {
    pub fn new(cell: f32) -> SpatialHash {
        assert!(cell > 0.0, "cell size must be positive");
        SpatialHash {
            cell,
            cells: HashMap::new(),
        }
    }

    pub fn clear(&mut self) {
        for bucket in self.cells.values_mut() {
            bucket.clear();
        }
        // Пустые бакеты оставляем: их Vec переиспользуются. Полный сброс — только
        // если таблица разрослась (иначе после большой волны память не отдаётся).
        if self.cells.len() > MAX_KEPT_CELLS {
            self.cells.clear();
        }
    }

    pub fn insert(&mut self, point: Vec2, entity: Entity) {
        let key = self.cell_of(point);
        self.cells.entry(key).or_default().push(entity);
    }

    fn cell_of(&self, point: Vec2) -> (i32, i32) {
        (
            (point.x / self.cell).floor() as i32,
            (point.y / self.cell).floor() as i32,
        )
    }

    /// All entities whose inserted point is inside the circle `(point, radius)`'s
    /// bounding box; callers do the exact distance check.
    pub fn query(&self, point: Vec2, radius: f32) -> Vec<Entity> {
        let mut found = Vec::new();
        self.query_into(point, radius, &mut found);
        found
    }

    pub fn query_into(&self, point: Vec2, radius: f32, found: &mut Vec<Entity>) {
        found.clear();
        let min = self.cell_of(point - Vec2::new(radius, radius));
        let max = self.cell_of(point + Vec2::new(radius, radius));
        for x in min.0..=max.0 {
            for y in min.1..=max.1 {
                if let Some(bucket) = self.cells.get(&(x, y)) {
                    found.extend_from_slice(bucket);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecs::Slab;

    #[test]
    fn query_finds_only_nearby_entities() {
        let mut slab: Slab<Vec2> = Slab::new();
        let mut hash = SpatialHash::new(64.0);

        let mut inserted = Vec::new();
        for (x, y) in [(0.0, 0.0), (30.0, 0.0), (500.0, 500.0), (-500.0, 10.0)] {
            let id = slab.insert(Vec2::new(x, y));
            hash.insert(Vec2::new(x, y), id);
            inserted.push((id, Vec2::new(x, y)));
        }

        let found = hash.query(Vec2::new(0.0, 0.0), 40.0);
        assert_eq!(found.len(), 2, "only the two points near the origin");
        for entity in found {
            let position = *slab.get(entity).unwrap();
            assert!(position.dist(Vec2::ZERO) <= 40.0);
        }

        assert!(hash.query(Vec2::new(10_000.0, 10_000.0), 32.0).is_empty());
    }

    #[test]
    fn clear_forgets_everything_and_reinserts() {
        let mut slab: Slab<u8> = Slab::new();
        let mut hash = SpatialHash::new(32.0);
        let id = slab.insert(1);
        hash.insert(Vec2::new(5.0, 5.0), id);
        assert_eq!(hash.query(Vec2::new(5.0, 5.0), 10.0).len(), 1);

        hash.clear();
        assert!(hash.query(Vec2::new(5.0, 5.0), 10.0).is_empty());

        hash.insert(Vec2::new(-5.0, -5.0), id);
        assert_eq!(hash.query(Vec2::new(-5.0, -5.0), 10.0).len(), 1);
    }

    #[test]
    fn negative_coordinates_work() {
        let mut slab: Slab<u8> = Slab::new();
        let mut hash = SpatialHash::new(100.0);
        let id = slab.insert(1);
        hash.insert(Vec2::new(-150.0, -250.0), id);
        assert_eq!(hash.query(Vec2::new(-150.0, -250.0), 1.0).len(), 1);
    }
}
