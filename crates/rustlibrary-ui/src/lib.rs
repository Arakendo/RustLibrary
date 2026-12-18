#![doc = include_str!("../README.md")]
//! Experimental renderer-independent UI contracts. Applications own state and effects.
pub mod model;
pub mod results;
#[cfg(feature = "theme")]
pub mod theme;
