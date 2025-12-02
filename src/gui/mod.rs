//! GUI module for SAFAS-RS
//!
//! Uses egui/eframe for cross-platform GUI rendering.

mod app;
mod panels;
mod video_viewer;
mod filter_dialog;
mod plot_window;

pub use app::SafasApp;
