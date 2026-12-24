//! INFO LOKER - simulasi karier headless dan deterministik.
//!
//! Crate ini sengaja tidak bergantung pada Bevy/GPU (lihat docs/06-Tech-Stack-Rust.md, ADR R-3)
//! agar bisa diuji, dijalankan di CI, dan dipakai simulator keseimbangan.

pub mod content;
pub mod ending;
pub mod loker;
pub mod model;
pub mod policy;
pub mod rng;
pub mod save;
pub mod sim;

pub use content::{Content, ContentData};
pub use model::*;
pub use rng::Rng;
pub use sim::{RunState, Sim};
