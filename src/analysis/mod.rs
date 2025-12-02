//! Analysis module
//!
//! Contains data structures and algorithms for floc property analysis.

mod properties;
mod morphology;

pub use properties::FlocProperties;
pub use morphology::calculate_morphology;
