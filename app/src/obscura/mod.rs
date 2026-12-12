#![allow(dead_code)] // wired into the app in a later commit

//! Obscura, the headless browser Godri uses as a helper for the read-only research agent
//! (docs/OBSCURA-STEALTH.md). Godri never downloads it: the user supplies the files and the
//! hashes pinned in `pin.json` decide whether they may run.

pub mod audit;
pub mod consent;
pub mod mcp;
pub mod pin;
pub mod rate;
pub mod research;
pub mod session;
pub mod process;

#[cfg(test)]
mod fake;
