//! Video viewer widget for displaying and navigating video frames

use eframe::egui::{self, Color32, Rect, Sense, Ui, Vec2};

/// Video viewer widget state
pub struct VideoViewer {
    /// Current zoom level
    pub zoom: f32,
    /// Pan offset
    pub pan: Vec2,
    /// Region of interest selection mode
    pub roi_mode: bool,
    /// Current ROI
    pub roi: Option<Rect>,
}

impl Default for VideoViewer {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: Vec2::ZERO,
            roi_mode: false,
            roi: None,
        }
    }
}

impl VideoViewer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Show the video viewer widget
    pub fn show(
        &mut self,
        ui: &mut Ui,
        texture: Option<&egui::TextureHandle>,
        frame_size: Vec2,
    ) -> VideoViewerResponse {
        let desired_size = frame_size * self.zoom;
        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());

        // Handle panning
        if response.dragged() {
            self.pan += response.drag_delta();
        }

        // Handle zoom with scroll
        if response.hovered() {
            ui.input(|i| {
                let scroll = i.scroll_delta;
                if scroll.y != 0.0 {
                    let old_zoom = self.zoom;
                    self.zoom = (self.zoom * (1.0 + scroll.y * 0.001)).clamp(0.1, 10.0);
                    
                    // Adjust pan to zoom towards cursor
                    if response.hover_pos().is_some() {
                        self.pan = self.pan * (self.zoom / old_zoom);
                    }
                }
            });
        }

        // Draw the frame
        if let Some(tex) = texture {
            ui.painter().image(
                tex.id(),
                rect,
                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            // Placeholder
            ui.painter().rect_filled(rect, 4.0, Color32::from_gray(30));
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "No Frame Loaded",
                egui::FontId::proportional(16.0),
                Color32::GRAY,
            );
        }

        // Draw ROI if in selection mode
        if self.roi_mode {
            if response.drag_started() {
                if let Some(pos) = response.interact_pointer_pos() {
                    self.roi = Some(Rect::from_min_max(pos, pos));
                }
            }
            if response.dragged() {
                if let (Some(roi), Some(pos)) = (self.roi.as_mut(), response.interact_pointer_pos()) {
                    *roi = Rect::from_min_max(roi.min, pos);
                }
            }
            
            if let Some(roi) = self.roi {
                ui.painter().rect_stroke(
                    roi,
                    0.0,
                    egui::Stroke::new(2.0, Color32::YELLOW),
                );
            }
        }

        VideoViewerResponse {
            clicked: response.clicked(),
            double_clicked: response.double_clicked(),
            hovered: response.hovered(),
            clicked_pos: response.interact_pointer_pos(),
        }
    }

    /// Reset view to default
    pub fn reset_view(&mut self) {
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
    }

    /// Start ROI selection mode
    pub fn start_roi_selection(&mut self) {
        self.roi_mode = true;
        self.roi = None;
    }

    /// Complete ROI selection
    pub fn complete_roi_selection(&mut self) -> Option<Rect> {
        self.roi_mode = false;
        self.roi.take()
    }
}

/// Response from the video viewer widget
pub struct VideoViewerResponse {
    pub clicked: bool,
    pub double_clicked: bool,
    pub hovered: bool,
    pub clicked_pos: Option<egui::Pos2>,
}
