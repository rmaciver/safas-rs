//! Image processing module
//!
//! Contains filters and segmentation algorithms for floc detection.

pub mod filters;
pub mod segmentation;
pub mod contours;

pub use filters::FilterConfig;
pub use segmentation::segment_image;
pub use contours::find_contours;
