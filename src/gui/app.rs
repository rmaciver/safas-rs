//! Main application state and UI logic

use eframe::egui::{self, Color32, RichText, Ui};
use std::path::PathBuf;
use image::GrayImage;

use crate::image::filters::{FilterConfig, FilterPipeline};
use crate::image::segmentation::{segment_image, regionprops};
use crate::tracking::{TrackedObject, TrackingState, Tracker};
use crate::io::config::AppConfig;
use crate::io::video::VideoFile;
use crate::io::export::export_to_excel;
use crate::analysis::FlocProperties;

// Unicode icons for consistent UI
mod icons {
    pub const FOLDER_OPEN: &str = "📂";
    pub const FILE: &str = "📄";
    pub const SAVE: &str = "💾";
    pub const PLAY: &str = "▶";
    pub const STOP: &str = "⏹";
    pub const PREV: &str = "◀";
    pub const NEXT: &str = "▶";
    pub const FIRST: &str = "⏮";
    pub const LAST: &str = "⏭";
    pub const PLUS: &str = "➕";
    pub const REFRESH: &str = "🔄";
    pub const FILTER: &str = "🔬";
    pub const TRACK: &str = "🎯";
    pub const CHART: &str = "📊";
    pub const INFO: &str = "ℹ";
    pub const CHECK: &str = "✓";
    pub const CROSS: &str = "✗";
    pub const EYE: &str = "👁";
    pub const TARGET: &str = "◎";
}

/// Main panel tabs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainPanel {
    Main,
    Filter,
    Tracking,
    Save,
    Plot,
}

/// Application state
pub struct SafasApp {
    // UI State
    current_panel: MainPanel,
    show_about: bool,
    
    // Configuration
    config: AppConfig,

    // File paths
    video_path: Option<PathBuf>,
    output_dir: Option<PathBuf>,

    // Video/Image data
    video_file: Option<VideoFile>,
    current_frame: usize,
    total_frames: usize,
    frame_texture: Option<egui::TextureHandle>,
    processed_texture: Option<egui::TextureHandle>,
    current_gray: Option<GrayImage>,
    current_binary: Option<GrayImage>,

    // Display options
    show_processed: bool,
    zoom: f32,
    
    // Filter settings
    filter_config: FilterConfig,
    filter_dirty: bool,  // Track if filters need reprocessing

    // Tracking
    tracking_state: TrackingState,
    tracker: Tracker,
    tracked_objects: Vec<TrackedObject>,
    selected_objects: Vec<usize>,
    new_objects: Vec<FlocProperties>,
    step_interval: usize,
    next_floc_id: u32,

    // Results
    results: Vec<FlocProperties>,

    // Save settings
    auto_name_output: bool,
    clear_after_save: bool,

    // Plot settings
    plot_x_var: String,
    plot_y_var: String,

    // Status
    status_message: String,
    video_loaded: bool,
    frame_dirty: bool,
}

impl SafasApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            current_panel: MainPanel::Main,
            show_about: false,
            config: AppConfig::default(),
            video_path: None,
            output_dir: None,
            video_file: None,
            current_frame: 0,
            total_frames: 0,
            frame_texture: None,
            processed_texture: None,
            current_gray: None,
            current_binary: None,
            show_processed: false,
            zoom: 1.0,
            filter_config: FilterConfig::default(),
            filter_dirty: false,
            tracking_state: TrackingState::Idle,
            tracker: Tracker::new(),
            tracked_objects: Vec::new(),
            selected_objects: Vec::new(),
            new_objects: Vec::new(),
            step_interval: 1,
            next_floc_id: 1,
            results: Vec::new(),
            auto_name_output: true,
            clear_after_save: false,
            plot_x_var: "equivalent_diameter".to_string(),
            plot_y_var: "settling_velocity".to_string(),
            status_message: "Welcome to SAFAS-RS! Load a video or image folder to begin.".to_string(),
            video_loaded: false,
            frame_dirty: true,
        }
    }

    // ==================== File Operations ====================

    fn open_file_dialog(&mut self) {
        use native_dialog::FileDialog;

        let result = FileDialog::new()
            .add_filter("Video Files", &["avi", "mp4", "mov", "mkv", "webm"])
            .add_filter("Image Files", &["png", "jpg", "jpeg", "tiff", "tif", "bmp"])
            .add_filter("All Files", &["*"])
            .show_open_single_file();

        match result {
            Ok(Some(path)) => {
                self.status_message = format!("Loading: {}", path.display());
                self.video_path = Some(path);
                self.load_video();
            }
            Ok(None) => {}
            Err(e) => {
                self.status_message = format!("Error: {}", e);
            }
        }
    }

    fn open_folder_dialog(&mut self) {
        use native_dialog::FileDialog;

        let result = FileDialog::new().show_open_single_dir();

        match result {
            Ok(Some(path)) => {
                self.status_message = format!("Loading sequence: {}", path.display());
                self.video_path = Some(path);
                self.load_video();
            }
            Ok(None) => {}
            Err(e) => {
                self.status_message = format!("Error: {}", e);
            }
        }
    }

    fn select_output_dir(&mut self) {
        use native_dialog::FileDialog;

        if let Ok(Some(path)) = FileDialog::new().show_open_single_dir() {
            self.status_message = format!("Output: {}", path.display());
            self.output_dir = Some(path);
        }
    }

    fn load_video(&mut self) {
        if let Some(ref path) = self.video_path {
            match VideoFile::open(path) {
                Ok(video) => {
                    self.total_frames = video.frame_count();
                    let status = if video.is_video() {
                        format!(
                            "{} Loaded video: {} frames, {}x{}, {:.1} fps",
                            icons::CHECK,
                            self.total_frames,
                            video.width(),
                            video.height(),
                            video.fps()
                        )
                    } else if video.is_sequence() {
                        format!(
                            "{} Loaded sequence: {} frames, {}x{}",
                            icons::CHECK,
                            self.total_frames,
                            video.width(),
                            video.height()
                        )
                    } else {
                        format!("{} Loaded image: {}x{}", icons::CHECK, video.width(), video.height())
                    };
                    self.video_file = Some(video);
                    self.video_loaded = true;
                    self.current_frame = 0;
                    self.frame_dirty = true;
                    self.status_message = status;

                    // Reset tracking
                    self.tracker = Tracker::new();
                    self.tracked_objects.clear();
                    self.results.clear();
                    self.new_objects.clear();
                    self.selected_objects.clear();
                    self.next_floc_id = 1;
                }
                Err(e) => {
                    self.status_message = format!("{} Error: {}", icons::CROSS, e);
                    self.video_loaded = false;
                }
            }
        }
    }

    // ==================== Frame Processing ====================

    fn load_current_frame(&mut self, ctx: &egui::Context) {
        if !self.frame_dirty || !self.video_loaded {
            return;
        }

        if let Some(ref mut video) = self.video_file {
            if let Err(e) = video.seek(self.current_frame) {
                self.status_message = format!("Seek error: {}", e);
                return;
            }

            match video.read_rgb() {
                Ok(rgb_image) => {
                    // Create raw frame texture
                    let size = [rgb_image.width() as usize, rgb_image.height() as usize];
                    let pixels: Vec<egui::Color32> = rgb_image
                        .pixels()
                        .map(|p| egui::Color32::from_rgb(p[0], p[1], p[2]))
                        .collect();

                    let color_image = egui::ColorImage { size, pixels };
                    self.frame_texture = Some(ctx.load_texture(
                        "current_frame",
                        color_image,
                        Default::default(),
                    ));

                    // Convert to grayscale
                    let gray = image::DynamicImage::ImageRgb8(rgb_image).to_luma8();
                    self.current_gray = Some(gray);
                    self.frame_dirty = false;
                    self.filter_dirty = true;  // New frame needs processing
                }
                Err(e) => {
                    self.status_message = format!("Frame error: {}", e);
                }
            }
        }
    }

    fn process_frame(&mut self, ctx: &egui::Context) {
        let gray = match &self.current_gray {
            Some(g) => g.clone(),
            None => return,
        };

        // Apply filter pipeline
        let pipeline = FilterPipeline::new(self.filter_config.clone());
        let binary = pipeline.apply(&gray);

        // Create processed frame texture
        let size = [binary.width() as usize, binary.height() as usize];
        let pixels: Vec<egui::Color32> = binary
            .pixels()
            .map(|p| {
                let v = p.0[0];
                egui::Color32::from_rgb(v, v, v)
            })
            .collect();

        let color_image = egui::ColorImage { size, pixels };
        self.processed_texture = Some(ctx.load_texture(
            "processed_frame",
            color_image,
            Default::default(),
        ));

        // Segment and detect objects
        let labeled = segment_image(&binary);
        let regions = regionprops(&labeled);

        // Convert to FlocProperties with filtering
        self.new_objects.clear();
        for region in regions {
            if region.area < self.filter_config.min_area
                || region.area > self.filter_config.max_area
            {
                continue;
            }

            let mut floc = FlocProperties::new(0, self.current_frame);
            floc.centroid = region.centroid;
            floc.bbox = region.bbox;
            floc.area = region.area;
            floc.perimeter = region.perimeter;
            floc.calculate_derived();

            if floc.circularity < self.filter_config.min_circularity
                || floc.circularity > self.filter_config.max_circularity
            {
                continue;
            }

            self.new_objects.push(floc);
        }

        self.current_binary = Some(binary);
        self.selected_objects.clear();
        self.filter_dirty = false;

        self.status_message = format!(
            "{} Frame {}: {} objects detected",
            icons::TARGET,
            self.current_frame + 1,
            self.new_objects.len()
        );
    }

    // ==================== Tracking ====================

    fn add_selected_to_tracking(&mut self) {
        let count = self.selected_objects.len();
        for &idx in &self.selected_objects.clone() {
            if let Some(floc) = self.new_objects.get(idx) {
                let mut tracked = TrackedObject::new(self.next_floc_id, self.current_frame);
                tracked.add_position(
                    self.current_frame,
                    floc.centroid.0,
                    floc.centroid.1,
                    floc.area as f32,
                );
                self.tracked_objects.push(tracked);

                let mut result_floc = floc.clone();
                result_floc.id = self.next_floc_id;
                self.results.push(result_floc);

                self.next_floc_id += 1;
            }
        }

        self.selected_objects.clear();
        self.status_message = format!("{} Added {} objects to tracking", icons::PLUS, count);
    }

    fn advance_and_track(&mut self, ctx: &egui::Context) {
        if self.current_frame + self.step_interval >= self.total_frames {
            self.status_message = format!("{} Reached end of video", icons::STOP);
            return;
        }

        self.current_frame += self.step_interval;
        self.frame_dirty = true;
        self.load_current_frame(ctx);
        self.process_frame(ctx);

        // Match tracks to new detections
        let mut matched_indices = Vec::new();
        let search_radius = self.config.tracking.max_search_radius;

        for track in &mut self.tracked_objects {
            if let Some(last_pos) = track.positions.last() {
                let last_x = last_pos.x;
                let last_y = last_pos.y;

                let mut best_idx = None;
                let mut best_dist = search_radius;

                for (idx, floc) in self.new_objects.iter().enumerate() {
                    if matched_indices.contains(&idx) {
                        continue;
                    }

                    let dx = floc.centroid.0 - last_x;
                    let dy = floc.centroid.1 - last_y;
                    let dist = (dx * dx + dy * dy).sqrt();

                    if dist < best_dist {
                        best_dist = dist;
                        best_idx = Some(idx);
                    }
                }

                if let Some(idx) = best_idx {
                    let floc = &self.new_objects[idx];
                    track.add_position(
                        self.current_frame,
                        floc.centroid.0,
                        floc.centroid.1,
                        floc.area as f32,
                    );
                    matched_indices.push(idx);

                    if track.positions.len() >= 2 {
                        let mut result_floc = floc.clone();
                        result_floc.id = track.id;
                        result_floc.settling_velocity = track
                            .average_velocity()
                            .map(|(_, vy)| vy.abs())
                            .unwrap_or(0.0);
                        self.results.push(result_floc);
                    }
                }
            }
        }

        self.status_message = format!(
            "{} Frame {}: matched {}/{} tracks",
            icons::TRACK,
            self.current_frame + 1,
            matched_indices.len(),
            self.tracked_objects.len()
        );
    }

    // ==================== Export ====================

    fn save_results(&mut self) {
        let output_path = if let Some(ref dir) = self.output_dir {
            let filename = if self.auto_name_output {
                let base = self
                    .video_path
                    .as_ref()
                    .and_then(|p| p.file_stem())
                    .and_then(|s| s.to_str())
                    .unwrap_or("output");
                format!("{}_results.xlsx", base)
            } else {
                "safas_results.xlsx".to_string()
            };
            dir.join(filename)
        } else {
            PathBuf::from("safas_results.xlsx")
        };

        match export_to_excel(&output_path, &self.results, &self.tracked_objects, &self.config) {
            Ok(()) => {
                self.status_message = format!("{} Saved: {}", icons::SAVE, output_path.display());
                if self.clear_after_save {
                    self.results.clear();
                    self.tracked_objects.clear();
                }
            }
            Err(e) => {
                self.status_message = format!("{} Save error: {}", icons::CROSS, e);
            }
        }
    }
}

// ==================== UI Implementation ====================

impl eframe::App for SafasApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Load frame if needed
        if self.video_loaded && self.frame_dirty {
            self.load_current_frame(ctx);
        }

        // Top menu bar
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button(format!("{} Open File...", icons::FILE)).clicked() {
                        self.open_file_dialog();
                        ui.close_menu();
                    }
                    if ui.button(format!("{} Open Folder...", icons::FOLDER_OPEN)).clicked() {
                        self.open_folder_dialog();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(format!("{} Save Results", icons::SAVE)).clicked() {
                        self.save_results();
                        ui.close_menu();
                    }
                    ui.separator();
                    #[cfg(not(target_arch = "wasm32"))]
                    if ui.button("Exit").clicked() {
                        std::process::exit(0);
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui.button("Reset Zoom").clicked() {
                        self.zoom = 1.0;
                        ui.close_menu();
                    }
                    ui.checkbox(&mut self.show_processed, "Show Processed Image");
                });

                ui.menu_button("Help", |ui| {
                    if ui.button(format!("{} About SAFAS-RS", icons::INFO)).clicked() {
                        self.show_about = true;
                        ui.close_menu();
                    }
                    if ui.button("Keyboard Shortcuts").clicked() {
                        self.status_message = "A=Add, N=Next+Track, P=Prev, Home/End, Esc=Clear".to_string();
                        ui.close_menu();
                    }
                });
            });
        });

        // About window
        if self.show_about {
            egui::Window::new("About SAFAS-RS")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0);
                        ui.heading(RichText::new("SAFAS-RS").size(28.0).strong());
                        ui.label(RichText::new("Sedimentation and Floc Analysis Software").italics());
                        ui.add_space(10.0);
                        ui.label("Version 0.1.0");
                        ui.label("Rust Edition");
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(10.0);
                        ui.label("Based on SAFAS by M. Ryan MacIver");
                        ui.hyperlink_to("github.com/rmaciver/safas", "https://github.com/rmaciver/safas");
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(10.0);
                        ui.label("Built with egui and Rust");
                        ui.add_space(10.0);
                        if ui.button("Close").clicked() {
                            self.show_about = false;
                        }
                        ui.add_space(10.0);
                    });
                });
        }

        // Status bar
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status_message);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.video_loaded {
                        ui.label(format!(
                            "Frame {}/{}  │  Tracks: {}  │  Results: {}",
                            self.current_frame + 1,
                            self.total_frames,
                            self.tracked_objects.len(),
                            self.results.len()
                        ));
                    }
                });
            });
        });

        // Left sidebar
        egui::SidePanel::left("left_panel")
            .resizable(true)
            .default_width(300.0)
            .min_width(250.0)
            .show(ctx, |ui| {
                // Tab bar
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.current_panel, MainPanel::Main, "Main");
                    ui.selectable_value(&mut self.current_panel, MainPanel::Filter, icons::FILTER);
                    ui.selectable_value(&mut self.current_panel, MainPanel::Tracking, icons::TRACK);
                    ui.selectable_value(&mut self.current_panel, MainPanel::Save, icons::SAVE);
                    ui.selectable_value(&mut self.current_panel, MainPanel::Plot, icons::CHART);
                });
                ui.separator();

                // Panel content with proper scroll area
                egui::ScrollArea::vertical()
                    .id_source("left_panel_scroll")
                    .show(ui, |ui| {
                        match self.current_panel {
                            MainPanel::Main => self.show_main_panel(ui),
                            MainPanel::Filter => self.show_filter_panel(ui, ctx),
                            MainPanel::Tracking => self.show_tracking_panel(ui, ctx),
                            MainPanel::Save => self.show_save_panel(ui),
                            MainPanel::Plot => self.show_plot_panel(ui),
                        }
                    });
            });

        // Central panel - video viewer
        egui::CentralPanel::default().show(ctx, |ui| {
            self.show_video_viewer(ui, ctx);
        });

        // Keyboard shortcuts
        self.handle_keyboard(ctx);
    }
}

impl SafasApp {
    fn show_main_panel(&mut self, ui: &mut Ui) {
        ui.heading("Input / Output");
        ui.add_space(10.0);

        // Input section
        ui.group(|ui| {
            ui.label(RichText::new(format!("{} Input", icons::FOLDER_OPEN)).strong());
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                if ui.button(format!("{} Open File", icons::FILE)).clicked() {
                    self.open_file_dialog();
                }
                if ui.button(format!("{} Open Folder", icons::FOLDER_OPEN)).clicked() {
                    self.open_folder_dialog();
                }
            });
            if let Some(ref path) = self.video_path {
                ui.label(format!(
                    "  {} {}",
                    icons::CHECK,
                    path.file_name().unwrap_or_default().to_string_lossy()
                ));
                if self.video_loaded {
                    ui.label(format!("     {} frames loaded", self.total_frames));
                }
            }
        });

        ui.add_space(10.0);

        // Output section
        ui.group(|ui| {
            ui.label(RichText::new(format!("{} Output", icons::SAVE)).strong());
            ui.add_space(5.0);
            if ui.button(format!("{} Select Directory", icons::FOLDER_OPEN)).clicked() {
                self.select_output_dir();
            }
            if let Some(ref path) = self.output_dir {
                ui.label(format!("  {}", path.display()));
            } else {
                ui.label("  (current directory)");
            }
        });

        ui.add_space(10.0);

        // Statistics
        if self.video_loaded {
            ui.group(|ui| {
                ui.label(RichText::new(format!("{} Statistics", icons::CHART)).strong());
                ui.add_space(5.0);
                ui.label(format!("  Tracked objects: {}", self.tracked_objects.len()));
                ui.label(format!("  Total measurements: {}", self.results.len()));
                ui.label(format!("  Detected in frame: {}", self.new_objects.len()));
            });
        }
    }

    fn show_filter_panel(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.heading(format!("{} Filter Parameters", icons::FILTER));
        ui.add_space(10.0);

        // Preprocessing
        ui.collapsing(RichText::new("Preprocessing").strong(), |ui| {
            ui.horizontal(|ui| {
                ui.label("Blur kernel:");
                if ui.add(egui::Slider::new(&mut self.filter_config.blur_kernel, 0..=31)).changed() {
                    self.filter_dirty = true;
                }
            });
            if ui.checkbox(&mut self.filter_config.apply_clahe, "Contrast enhancement (CLAHE)").changed() {
                self.filter_dirty = true;
            }
        });

        // Thresholding
        ui.collapsing(RichText::new("Thresholding").strong(), |ui| {
            ui.horizontal(|ui| {
                ui.label("Method:");
            });
            ui.horizontal(|ui| {
                for method in ["otsu", "adaptive", "manual"] {
                    if ui.selectable_label(self.filter_config.threshold_method == method, method).clicked() {
                        self.filter_config.threshold_method = method.to_string();
                        self.filter_dirty = true;
                    }
                }
            });

            if self.filter_config.threshold_method == "manual" {
                ui.horizontal(|ui| {
                    ui.label("Value:");
                    if ui.add(egui::Slider::new(&mut self.filter_config.threshold_value, 0..=255)).changed() {
                        self.filter_dirty = true;
                    }
                });
            }

            if ui.checkbox(&mut self.filter_config.invert, "Invert (dark objects on light background)").changed() {
                self.filter_dirty = true;
            }
        });

        // Morphology
        ui.collapsing(RichText::new("Morphology").strong(), |ui| {
            ui.horizontal(|ui| {
                ui.label("Opening:");
                if ui.add(egui::Slider::new(&mut self.filter_config.morph_open_size, 0..=15)).changed() {
                    self.filter_dirty = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Closing:");
                if ui.add(egui::Slider::new(&mut self.filter_config.morph_close_size, 0..=15)).changed() {
                    self.filter_dirty = true;
                }
            });
        });

        // Size filters
        ui.collapsing(RichText::new("Size Filters").strong(), |ui| {
            ui.horizontal(|ui| {
                ui.label("Min area (px²):");
                if ui.add(egui::DragValue::new(&mut self.filter_config.min_area).speed(10)).changed() {
                    self.filter_dirty = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Max area (px²):");
                if ui.add(egui::DragValue::new(&mut self.filter_config.max_area).speed(100)).changed() {
                    self.filter_dirty = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Min circularity:");
                if ui.add(egui::Slider::new(&mut self.filter_config.min_circularity, 0.0..=1.0)).changed() {
                    self.filter_dirty = true;
                }
            });
        });

        ui.add_space(15.0);
        ui.separator();
        ui.add_space(10.0);

        // Process button - MANUAL processing for speed
        let process_text = if self.filter_dirty {
            format!("{} Apply Filters *", icons::REFRESH)
        } else {
            format!("{} Apply Filters", icons::REFRESH)
        };

        if ui.add_sized([ui.available_width(), 30.0], egui::Button::new(process_text)).clicked() {
            self.process_frame(ctx);
        }

        ui.add_space(5.0);
        ui.checkbox(&mut self.show_processed, format!("{} Show processed image", icons::EYE));

        if self.filter_dirty {
            ui.add_space(5.0);
            ui.label(RichText::new("* Filters changed - click Apply to update").small().italics());
        }
    }

    fn show_tracking_panel(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.heading(format!("{} Object Tracking", icons::TRACK));
        ui.add_space(10.0);

        // Frame navigation
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Navigation").strong());
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                if ui.button(icons::FIRST).on_hover_text("First frame").clicked() {
                    self.current_frame = 0;
                    self.frame_dirty = true;
                }
                if ui.button(icons::PREV).on_hover_text("Previous").clicked() && self.current_frame > 0 {
                    self.current_frame = self.current_frame.saturating_sub(self.step_interval);
                    self.frame_dirty = true;
                }
                ui.label(format!("{} / {}", self.current_frame + 1, self.total_frames));
                if ui.button(icons::NEXT).on_hover_text("Next").clicked() {
                    if self.current_frame + self.step_interval < self.total_frames {
                        self.current_frame += self.step_interval;
                        self.frame_dirty = true;
                    }
                }
                if ui.button(icons::LAST).on_hover_text("Last frame").clicked() {
                    self.current_frame = self.total_frames.saturating_sub(1);
                    self.frame_dirty = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Step:");
                ui.add(egui::DragValue::new(&mut self.step_interval).clamp_range(1..=100));
            });
        });

        ui.add_space(10.0);

        // Detected objects - FIXED: use id_source and proper sizing
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(format!("{} Detected Objects ({})", icons::TARGET, self.new_objects.len())).strong());
            ui.add_space(5.0);

            let available_height = 150.0;
            egui::ScrollArea::vertical()
                .id_source("detected_objects_scroll")
                .max_height(available_height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width() - 10.0);
                    for (idx, floc) in self.new_objects.iter().enumerate() {
                        let selected = self.selected_objects.contains(&idx);
                        let text = format!(
                            "  #{:3} │ d={:5.1} │ c={:.2} │ ({:.0},{:.0})",
                            idx + 1,
                            floc.equivalent_diameter,
                            floc.circularity,
                            floc.centroid.0,
                            floc.centroid.1
                        );
                        if ui.selectable_label(selected, text).clicked() {
                            if selected {
                                self.selected_objects.retain(|&x| x != idx);
                            } else {
                                self.selected_objects.push(idx);
                            }
                        }
                    }
                });

            ui.add_space(5.0);
            ui.horizontal(|ui| {
                if ui.button("Select All").clicked() {
                    self.selected_objects = (0..self.new_objects.len()).collect();
                }
                if ui.button("Clear").clicked() {
                    self.selected_objects.clear();
                }
            });
        });

        ui.add_space(10.0);

        // Tracking controls
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Controls").strong());
            ui.add_space(5.0);

            let add_text = format!("{} Add Selected ({})", icons::PLUS, self.selected_objects.len());
            if ui.add_sized([ui.available_width(), 25.0], egui::Button::new(add_text)).clicked() {
                self.add_selected_to_tracking();
            }

            let track_text = format!("{} Next + Track (N)", icons::PLAY);
            if ui.add_sized([ui.available_width(), 25.0], egui::Button::new(track_text)).clicked() {
                self.advance_and_track(ctx);
            }
        });

        ui.add_space(10.0);

        // Active tracks - FIXED: use id_source
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(format!("{} Active Tracks ({})", icons::CHART, self.tracked_objects.len())).strong());
            ui.add_space(5.0);

            egui::ScrollArea::vertical()
                .id_source("active_tracks_scroll")
                .max_height(120.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width() - 10.0);
                    for track in &self.tracked_objects {
                        let vel = track.average_velocity().map(|(_, vy)| vy.abs()).unwrap_or(0.0);
                        let text = format!(
                            "  Track #{:3} │ {} pts │ v={:.2} px/f",
                            track.id,
                            track.positions.len(),
                            vel
                        );
                        ui.label(text);
                    }
                });
        });
    }

    fn show_save_panel(&mut self, ui: &mut Ui) {
        ui.heading(format!("{} Save Results", icons::SAVE));
        ui.add_space(10.0);

        ui.group(|ui| {
            ui.label(RichText::new("Options").strong());
            ui.add_space(5.0);
            ui.checkbox(&mut self.auto_name_output, "Auto-name from video file");
            ui.checkbox(&mut self.clear_after_save, "Clear data after saving");
        });

        ui.add_space(10.0);

        ui.group(|ui| {
            ui.label(RichText::new("Summary").strong());
            ui.add_space(5.0);
            ui.label(format!("  Tracked objects: {}", self.tracked_objects.len()));
            ui.label(format!("  Total measurements: {}", self.results.len()));
        });

        ui.add_space(20.0);

        let save_text = format!("{} Save to Excel (.xlsx)", icons::SAVE);
        if ui.add_sized([ui.available_width(), 40.0], egui::Button::new(save_text)).clicked() {
            self.save_results();
        }

        if self.results.is_empty() {
            ui.add_space(10.0);
            ui.label(RichText::new("No data to save. Track some objects first.").italics());
        }
    }

    fn show_plot_panel(&mut self, ui: &mut Ui) {
        ui.heading(format!("{} Data Visualization", icons::CHART));
        ui.add_space(10.0);

        let variables = [
            "equivalent_diameter",
            "settling_velocity",
            "area",
            "circularity",
            "solidity",
            "aspect_ratio",
        ];

        ui.group(|ui| {
            ui.label(RichText::new("Variables").strong());
            ui.add_space(5.0);

            egui::ComboBox::from_label("X-Axis")
                .selected_text(&self.plot_x_var)
                .show_ui(ui, |ui| {
                    for var in &variables {
                        ui.selectable_value(&mut self.plot_x_var, var.to_string(), *var);
                    }
                });

            egui::ComboBox::from_label("Y-Axis")
                .selected_text(&self.plot_y_var)
                .show_ui(ui, |ui| {
                    for var in &variables {
                        ui.selectable_value(&mut self.plot_y_var, var.to_string(), *var);
                    }
                });
        });

        ui.add_space(10.0);

        if !self.results.is_empty() {
            use egui::plot::{Plot, Points};

            let get_value = |floc: &FlocProperties, var: &str| -> f64 {
                match var {
                    "equivalent_diameter" => floc.equivalent_diameter as f64,
                    "settling_velocity" => floc.settling_velocity as f64,
                    "area" => floc.area as f64,
                    "circularity" => floc.circularity as f64,
                    "solidity" => floc.solidity as f64,
                    "aspect_ratio" => floc.aspect_ratio as f64,
                    _ => 0.0,
                }
            };

            let points: Vec<[f64; 2]> = self
                .results
                .iter()
                .map(|r| [get_value(r, &self.plot_x_var), get_value(r, &self.plot_y_var)])
                .filter(|[x, y]| x.is_finite() && y.is_finite())
                .collect();

            ui.label(format!("{} points", points.len()));

            Plot::new("result_plot").height(250.0).show(ui, |plot_ui| {
                if !points.is_empty() {
                    plot_ui.points(
                        Points::new(points)
                            .radius(4.0)
                            .color(Color32::from_rgb(66, 135, 245)),
                    );
                }
            });
        } else {
            ui.label(RichText::new("No data to plot. Track some objects first.").italics());
        }
    }

    fn show_video_viewer(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        if !self.video_loaded {
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(50.0);
                    ui.heading("Welcome to SAFAS-RS");
                    ui.add_space(20.0);
                    ui.label("Load a video file or image folder to begin analysis.");
                    ui.add_space(20.0);
                    if ui.button(format!("{} Open File", icons::FILE)).clicked() {
                        self.open_file_dialog();
                    }
                    if ui.button(format!("{} Open Folder", icons::FOLDER_OPEN)).clicked() {
                        self.open_folder_dialog();
                    }
                });
            });
            return;
        }

        // Frame slider at bottom
        egui::TopBottomPanel::bottom("frame_slider").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Frame:");
                let old_frame = self.current_frame;
                ui.add(
                    egui::Slider::new(&mut self.current_frame, 0..=self.total_frames.saturating_sub(1))
                        .show_value(true),
                );
                if self.current_frame != old_frame {
                    self.frame_dirty = true;
                }
                ui.separator();
                ui.label(format!("Zoom: {:.0}%", self.zoom * 100.0));
            });
        });

        // Image display
        egui::CentralPanel::default().show_inside(ui, |ui| {
            egui::ScrollArea::both().show(ui, |ui| {
                let texture = if self.show_processed {
                    self.processed_texture.as_ref()
                } else {
                    self.frame_texture.as_ref()
                };

                if let Some(tex) = texture {
                    let size = tex.size_vec2() * self.zoom;
                    let image = egui::Image::new(tex.id(), size);
                    let response = ui.add(image.sense(egui::Sense::click_and_drag()));

                    // Draw overlays
                    let painter = ui.painter();
                    let image_rect = response.rect;

                    // Draw detected objects
                    for (idx, floc) in self.new_objects.iter().enumerate() {
                        let x = image_rect.left() + floc.centroid.0 * self.zoom;
                        let y = image_rect.top() + floc.centroid.1 * self.zoom;
                        let center = egui::pos2(x, y);
                        let radius = (floc.equivalent_diameter / 2.0 * self.zoom).max(5.0);

                        let color = if self.selected_objects.contains(&idx) {
                            Color32::GREEN
                        } else {
                            Color32::YELLOW
                        };

                        painter.circle_stroke(center, radius, egui::Stroke::new(2.0, color));
                    }

                    // Draw tracked objects
                    for track in &self.tracked_objects {
                        if let Some(pos) = track.positions.last() {
                            if pos.frame == self.current_frame {
                                let x = image_rect.left() + pos.x * self.zoom;
                                let y = image_rect.top() + pos.y * self.zoom;
                                painter.circle_stroke(
                                    egui::pos2(x, y),
                                    10.0,
                                    egui::Stroke::new(3.0, Color32::RED),
                                );
                            }
                        }
                    }

                    // Handle zoom
                    if response.hovered() {
                        ui.input(|i| {
                            if i.scroll_delta.y != 0.0 {
                                self.zoom = (self.zoom + i.scroll_delta.y * 0.002).clamp(0.1, 5.0);
                            }
                        });
                    }

                    // Handle click to select
                    if response.clicked() {
                        if let Some(pos) = response.interact_pointer_pos() {
                            let click_x = (pos.x - image_rect.left()) / self.zoom;
                            let click_y = (pos.y - image_rect.top()) / self.zoom;

                            let mut closest_idx = None;
                            let mut closest_dist = 30.0f32;

                            for (idx, floc) in self.new_objects.iter().enumerate() {
                                let dx = floc.centroid.0 - click_x;
                                let dy = floc.centroid.1 - click_y;
                                let dist = (dx * dx + dy * dy).sqrt();
                                if dist < closest_dist {
                                    closest_dist = dist;
                                    closest_idx = Some(idx);
                                }
                            }

                            if let Some(idx) = closest_idx {
                                if self.selected_objects.contains(&idx) {
                                    self.selected_objects.retain(|&x| x != idx);
                                } else {
                                    self.selected_objects.push(idx);
                                }
                            }
                        }
                    }
                } else {
                    let size = egui::vec2(640.0, 480.0);
                    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    ui.painter().rect_filled(rect, 0.0, Color32::from_gray(30));
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "Loading...",
                        egui::FontId::default(),
                        Color32::WHITE,
                    );
                }
            });
        });
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        let add_pressed = ctx.input(|i| i.key_pressed(egui::Key::A));
        let next_pressed = ctx.input(|i| i.key_pressed(egui::Key::N));
        let prev_pressed = ctx.input(|i| i.key_pressed(egui::Key::P));
        let home_pressed = ctx.input(|i| i.key_pressed(egui::Key::Home));
        let end_pressed = ctx.input(|i| i.key_pressed(egui::Key::End));
        let esc_pressed = ctx.input(|i| i.key_pressed(egui::Key::Escape));

        if add_pressed && !self.selected_objects.is_empty() {
            self.add_selected_to_tracking();
        }

        if next_pressed && self.video_loaded {
            self.advance_and_track(ctx);
        }

        if prev_pressed && self.current_frame > 0 {
            self.current_frame = self.current_frame.saturating_sub(self.step_interval);
            self.frame_dirty = true;
        }

        if home_pressed {
            self.current_frame = 0;
            self.frame_dirty = true;
        }

        if end_pressed {
            self.current_frame = self.total_frames.saturating_sub(1);
            self.frame_dirty = true;
        }

        if esc_pressed {
            self.selected_objects.clear();
        }
    }
}