//! Input/Output module
//!
//! Handles configuration files, video loading, and data export.

pub mod config;
pub mod video;
pub mod export;

pub use config::AppConfig;
pub use export::ExcelExporter;
