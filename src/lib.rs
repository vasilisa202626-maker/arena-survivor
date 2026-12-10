//! Arena Survivor — engine core.
//!
//! Everything here is plain `std`: math, entity storage, spatial indexing,
//! timing, camera, particles and the game rules. Rendering lives in the
//! binary (`main.rs`) so the whole simulation can be tested headlessly.

pub mod camera;
pub mod ecs;
pub mod game;
pub mod math;
pub mod particles;
pub mod rng;
pub mod spatial;
pub mod time;
