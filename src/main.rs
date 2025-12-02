//! SAFAS-RS: Sedimentation and Floc Analysis Software
//!
//! A Rust implementation of the SAFAS Python package for processing
//! and analyzing images/videos of flocs (aggregates/cohesive sediments).

mod gui;
mod image;
mod tracking;
mod io;
mod analysis;

use eframe::egui;
use gui::SafasApp;

fn main() -> eframe::Result<()> {
    env_logger::init();

    let native_options = eframe::NativeOptions {
        initial_window_size: Some(egui::vec2(1400.0, 900.0)),
        min_window_size: Some(egui::vec2(800.0, 600.0)),
        ..Default::default()
    };

    eframe::run_native(
        "SAFAS-RS - Sedimentation and Floc Analysis Software",
        native_options,
        Box::new(|cc| Box::new(SafasApp::new(cc))),
    )
}
