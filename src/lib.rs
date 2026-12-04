pub mod admin;
mod app;
mod config;
mod console;
pub mod http;
pub mod jobs;
pub mod listeners;
pub mod models;
pub mod policies;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};

/// Halogen's agent skill, whose samples compile against The Forge.
#[cfg(doctest)]
#[doc = include_str!("../../../crates/halogen/resources/agents/halogen/SKILL.md")]
struct AgentSkill;
