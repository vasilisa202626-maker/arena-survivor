//! Entity storage with generational ids.
//!
//! A slot index is reused after removal, but its generation is bumped, so stale
//! ids never touch the new value. This is the classic small-game ECS building
//! block and it keeps enemy lists dense and cache-friendly.

/// Stable handle to one stored value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity(u64);

impl Entity {
    fn new(index: u32, generation: u32) -> Entity {
        Entity(((generation as u64) << 32) | index as u64)
    }

    pub fn index(self) -> u32 {
        (self.0 & 0xFFFF_FFFF) as u32
    }

    pub fn generation(self) -> u32 {
        (self.0 >> 32) as u32
    }
}

/// Dense storage with stable-but-versioned ids.
#[derive(Debug, Clone)]
pub struct Slab<T> {
    slots: Vec<Option<T>>,
    generations: Vec<u32>,
    free: Vec<u32>,
}

impl<T> Default for Slab<T> {
    fn default() -> Self {
        Slab {
            slots: Vec::new(),
            generations: Vec::new(),
            free: Vec::new(),
        }
    }
}

impl<T> Slab<T> {
    pub fn new() -> Slab<T> {
        Slab::default()
    }

    pub fn insert(&mut self, value: T) -> Entity {
        if let Some(index) = self.free.pop() {
            self.slots[index as usize] = Some(value);
            Entity::new(index, self.generations[index as usize])
        } else {
            let index = self.slots.len() as u32;
            self.slots.push(Some(value));
            self.generations.push(0);
            Entity::new(index, 0)
        }
    }

    pub fn get(&self, entity: Entity) -> Option<&T> {
        let index = entity.index() as usize;
        match self.slots.get(index) {
            Some(Some(value)) if entity.generation() == self.generations[index] => Some(value),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, entity: Entity) -> Option<&mut T> {
        let index = entity.index() as usize;
        match self.slots.get_mut(index) {
            Some(Some(value)) if entity.generation() == self.generations[index] => Some(value),
            _ => None,
        }
    }

    pub fn contains(&self, entity: Entity) -> bool {
        self.get(entity).is_some()
    }

    pub fn remove(&mut self, entity: Entity) -> Option<T> {
        if !self.contains(entity) {
            return None;
        }
        let index = entity.index() as usize;
        let value = self.slots[index].take();
        // Bump the generation so old handles become innocent.
        self.generations[index] = self.generations[index].wrapping_add(1);
        self.free.push(entity.index());
        value
    }

    pub fn len(&self) -> usize {
        self.slots.iter().filter(|slot| slot.is_some()).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&mut self) {
        self.slots.clear();
        self.generations.clear();
        self.free.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = (Entity, &T)> + '_ {
        self.slots
            .iter()
            .enumerate()
            .filter_map(move |(index, slot)| {
                slot.as_ref()
                    .map(|value| (Entity::new(index as u32, self.generations[index]), value))
            })
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Entity, &mut T)> + '_ {
        let generations = &self.generations;
        self.slots
            .iter_mut()
            .enumerate()
            .filter_map(move |(index, slot)| {
                slot.as_mut()
                    .map(|value| (Entity::new(index as u32, generations[index]), value))
            })
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut T> + '_ {
        self.slots.iter_mut().filter_map(|slot| slot.as_mut())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_get_remove() {
        let mut slab: Slab<i32> = Slab::new();
        let a = slab.insert(1);
        let b = slab.insert(2);
        assert_eq!(slab.get(a), Some(&1));
        assert_eq!(slab.get(b), Some(&2));
        assert_eq!(slab.len(), 2);

        assert_eq!(slab.remove(a), Some(1));
        assert_eq!(slab.get(a), None, "removed id must not resolve");
        assert_eq!(slab.get(b), Some(&2));
        assert_eq!(slab.len(), 1);
    }

    #[test]
    fn slot_reuse_bumps_generation() {
        let mut slab: Slab<&'static str> = Slab::new();
        let old = slab.insert("old");
        slab.remove(old);
        let new = slab.insert("new");
        assert_eq!(new.index(), old.index(), "slot should be reused");
        assert_ne!(new.generation(), old.generation());
        assert_eq!(slab.get(new), Some(&"new"));
        assert_eq!(
            slab.get(old),
            None,
            "stale handle must not see the new value"
        );
    }

    #[test]
    fn iteration_visits_live_values() {
        let mut slab: Slab<u32> = Slab::new();
        let a = slab.insert(10);
        slab.insert(20);
        slab.insert(30);
        slab.remove(a);
        let values: Vec<u32> = slab.iter().map(|(_, value)| *value).collect();
        assert_eq!(values, vec![20, 30]);
        assert_eq!(slab.values_mut().count(), 2);
    }
}
