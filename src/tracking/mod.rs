//! Object tracking module
//!
//! Implements particle tracking for flocs across video frames.

mod tracker;
mod state;

pub use tracker::{Tracker, TrackingConfig};
pub use state::{TrackedObject, TrackingState};
