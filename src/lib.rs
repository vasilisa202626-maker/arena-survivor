//! Arena Survivor - engine core.
//!
//! Everything here is plain `std`: math, entity storage, spatial indexing,
//! timing, camera, particles, meta progression and the game rules. Rendering
//! lives in the binary (`main.rs`) so the whole simulation can be tested
//! headlessly.

pub mod audio;
pub mod balance;
pub mod bot;
pub mod biomes;
pub mod contracts;
pub mod camera;
pub mod characters;
pub mod ecs;
pub mod floating;
pub mod game;
pub mod math;
pub mod meta;
pub mod momentum;
pub mod particles;
pub mod rng;
pub mod relics;
pub mod gear;
pub mod fusion;
pub mod shop;
pub mod bosses;
pub mod run_save;
pub mod spatial;
pub mod synergy;
pub mod time;
