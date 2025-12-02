//! Filter configuration dialog

use eframe::egui::{self, Window};
use crate::image::filters::FilterConfig;

/// Filter dialog state
pub struct FilterDialog {
    pub open: bool,
    pub config: FilterConfig,
    pub preview_enabled: bool,
}

impl Default for FilterDialog {
    fn default() -> Self {
        Self {
            open: false,
            config: FilterConfig::default(),
            preview_enabled: true,
        }
    }
}

impl FilterDialog {
    /// Show the filter dialog window
    pub fn show(&mut self, ctx: &egui::Context) -> Option<FilterConfig> {
        let mut result = None;
        let mut should_close = false;

        if !self.open {
            return None;
        }

        Window::new("Filter Parameters")
            .resizable(true)
            .default_width(400.0)
            .show(ctx, |ui| {
                ui.heading("Image Processing Pipeline");
                ui.add_space(10.0);

                // Preprocessing
                ui.collapsing("Preprocessing", |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Gaussian Blur:");
                        ui.add(egui::Slider::new(&mut self.config.blur_kernel, 1..=31).suffix(" px"));
                    });

                    ui.checkbox(&mut self.config.apply_clahe, "Apply CLAHE (Contrast Enhancement)");
                    
                    if self.config.apply_clahe {
                        ui.horizontal(|ui| {
                            ui.label("Clip Limit:");
                            ui.add(egui::Slider::new(&mut self.config.clahe_clip_limit, 1.0..=10.0));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Tile Size:");
                            ui.add(egui::Slider::new(&mut self.config.clahe_tile_size, 2..=16));
                        });
                    }
                });

                ui.add_space(5.0);

                // Thresholding
                ui.collapsing("Thresholding", |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Method:");
                        egui::ComboBox::from_id_source("thresh_method")
                            .selected_text(&self.config.threshold_method)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.config.threshold_method, "otsu".to_string(), "Otsu (Auto)");
                                ui.selectable_value(&mut self.config.threshold_method, "adaptive".to_string(), "Adaptive");
                                ui.selectable_value(&mut self.config.threshold_method, "manual".to_string(), "Manual");
                            });
                    });

                    if self.config.threshold_method == "manual" {
                        ui.horizontal(|ui| {
                            ui.label("Threshold Value:");
                            ui.add(egui::Slider::new(&mut self.config.threshold_value, 0..=255));
                        });
                    }

                    if self.config.threshold_method == "adaptive" {
                        ui.horizontal(|ui| {
                            ui.label("Block Size:");
                            ui.add(egui::Slider::new(&mut self.config.adaptive_block_size, 3..=99));
                        });
                        ui.horizontal(|ui| {
                            ui.label("C Value:");
                            ui.add(egui::Slider::new(&mut self.config.adaptive_c, -20..=20));
                        });
                    }

                    ui.checkbox(&mut self.config.invert, "Invert (dark objects on light background)");
                });

                ui.add_space(5.0);

                // Morphological operations
                ui.collapsing("Morphology", |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Opening (remove noise):");
                        ui.add(egui::Slider::new(&mut self.config.morph_open_size, 0..=15).suffix(" px"));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Closing (fill holes):");
                        ui.add(egui::Slider::new(&mut self.config.morph_close_size, 0..=15).suffix(" px"));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Erosion:");
                        ui.add(egui::Slider::new(&mut self.config.morph_erode_size, 0..=15).suffix(" px"));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Dilation:");
                        ui.add(egui::Slider::new(&mut self.config.morph_dilate_size, 0..=15).suffix(" px"));
                    });
                });

                ui.add_space(5.0);

                // Size filtering
                ui.collapsing("Size Filters", |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Min Area:");
                        ui.add(egui::DragValue::new(&mut self.config.min_area).speed(10).suffix(" px²"));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Max Area:");
                        ui.add(egui::DragValue::new(&mut self.config.max_area).speed(100).suffix(" px²"));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Min Circularity:");
                        ui.add(egui::Slider::new(&mut self.config.min_circularity, 0.0..=1.0));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Max Circularity:");
                        ui.add(egui::Slider::new(&mut self.config.max_circularity, 0.0..=1.0));
                    });
                });

                ui.add_space(10.0);
                ui.separator();

                // Preview toggle
                ui.checkbox(&mut self.preview_enabled, "Live Preview");

                ui.add_space(10.0);

                // Action buttons
                ui.horizontal(|ui| {
                    if ui.button("Apply").clicked() {
                        result = Some(self.config.clone());
                    }
                    if ui.button("Reset").clicked() {
                        self.config = FilterConfig::default();
                    }
                    if ui.button("Cancel").clicked() {
                        should_close = true;
                    }
                });
            });

        if should_close {
            self.open = false;
        }

        result
    }
}
