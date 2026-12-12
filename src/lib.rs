//! Arena Survivor - engine core.
//!
//! Everything here is plain `std`: math, entity storage, spatial indexing,
//! timing, camera, particles, meta progression and the game rules. Rendering
//! lives in the binary (`main.rs`) so the whole simulation can be tested
//! headlessly.

pub mod arena_events;
pub mod audio;
pub mod balance;
pub mod biomes;
pub mod bosses;
pub mod bot;
pub mod camera;
pub mod characters;
pub mod codex;
pub mod contracts;
pub mod ecs;
pub mod floating;
pub mod fusion;
pub mod game;
pub mod gear;
pub mod hero_traits;
pub mod math;
pub mod menu;
pub mod meta;
pub mod momentum;
pub mod particles;
pub mod profile;
pub mod relics;
pub mod rng;
pub mod run_save;
pub mod secret_rooms;
pub mod shop;
pub mod spatial;
pub mod synergy;
pub mod time;
pub mod trials;
pub mod tutorial;
pub mod ui;
pub mod visual;
