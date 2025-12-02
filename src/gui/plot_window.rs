//! Plot window for visualizing analysis results

use eframe::egui::{self, Color32, Window};
use egui::plot::{Legend, Line, Plot, Points};

use crate::analysis::FlocProperties;

/// Available variables for plotting
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlotVariable {
    EquivalentDiameter,
    SettlingVelocity,
    Area,
    Perimeter,
    Circularity,
    Solidity,
    AspectRatio,
    Eccentricity,
    ConvexArea,
    MajorAxisLength,
    MinorAxisLength,
}

impl PlotVariable {
    pub fn name(&self) -> &'static str {
        match self {
            PlotVariable::EquivalentDiameter => "Equivalent Diameter (px)",
            PlotVariable::SettlingVelocity => "Settling Velocity (px/frame)",
            PlotVariable::Area => "Area (px²)",
            PlotVariable::Perimeter => "Perimeter (px)",
            PlotVariable::Circularity => "Circularity",
            PlotVariable::Solidity => "Solidity",
            PlotVariable::AspectRatio => "Aspect Ratio",
            PlotVariable::Eccentricity => "Eccentricity",
            PlotVariable::ConvexArea => "Convex Area (px²)",
            PlotVariable::MajorAxisLength => "Major Axis (px)",
            PlotVariable::MinorAxisLength => "Minor Axis (px)",
        }
    }

    pub fn extract(&self, props: &FlocProperties) -> f64 {
        match self {
            PlotVariable::EquivalentDiameter => props.equivalent_diameter as f64,
            PlotVariable::SettlingVelocity => props.settling_velocity as f64,
            PlotVariable::Area => props.area as f64,
            PlotVariable::Perimeter => props.perimeter as f64,
            PlotVariable::Circularity => props.circularity as f64,
            PlotVariable::Solidity => props.solidity as f64,
            PlotVariable::AspectRatio => props.aspect_ratio as f64,
            PlotVariable::Eccentricity => props.eccentricity as f64,
            PlotVariable::ConvexArea => props.convex_area as f64,
            PlotVariable::MajorAxisLength => props.major_axis_length as f64,
            PlotVariable::MinorAxisLength => props.minor_axis_length as f64,
        }
    }

    pub fn all() -> Vec<PlotVariable> {
        vec![
            PlotVariable::EquivalentDiameter,
            PlotVariable::SettlingVelocity,
            PlotVariable::Area,
            PlotVariable::Perimeter,
            PlotVariable::Circularity,
            PlotVariable::Solidity,
            PlotVariable::AspectRatio,
            PlotVariable::Eccentricity,
            PlotVariable::ConvexArea,
            PlotVariable::MajorAxisLength,
            PlotVariable::MinorAxisLength,
        ]
    }
}

/// Plot window state
pub struct PlotWindow {
    pub open: bool,
    pub x_var: PlotVariable,
    pub y_var: PlotVariable,
    pub show_regression: bool,
    pub log_x: bool,
    pub log_y: bool,
    pub point_size: f32,
}

impl Default for PlotWindow {
    fn default() -> Self {
        Self {
            open: false,
            x_var: PlotVariable::EquivalentDiameter,
            y_var: PlotVariable::SettlingVelocity,
            show_regression: false,
            log_x: false,
            log_y: false,
            point_size: 4.0,
        }
    }
}

impl PlotWindow {
    /// Show the plot window
    pub fn show(&mut self, ctx: &egui::Context, data: &[FlocProperties]) {
        if !self.open {
            return;
        }

        Window::new("Data Plot")
            .open(&mut self.open)
            .resizable(true)
            .default_size([600.0, 500.0])
            .show(ctx, |ui| {
                // Variable selection
                ui.horizontal(|ui| {
                    ui.label("X:");
                    egui::ComboBox::from_id_source("x_var")
                        .selected_text(self.x_var.name())
                        .show_ui(ui, |ui| {
                            for var in PlotVariable::all() {
                                ui.selectable_value(&mut self.x_var, var, var.name());
                            }
                        });

                    ui.separator();

                    ui.label("Y:");
                    egui::ComboBox::from_id_source("y_var")
                        .selected_text(self.y_var.name())
                        .show_ui(ui, |ui| {
                            for var in PlotVariable::all() {
                                ui.selectable_value(&mut self.y_var, var, var.name());
                            }
                        });
                });

                // Plot options
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.log_x, "Log X");
                    ui.checkbox(&mut self.log_y, "Log Y");
                    ui.checkbox(&mut self.show_regression, "Show Regression");
                    ui.add(egui::Slider::new(&mut self.point_size, 1.0..=10.0).text("Point Size"));
                });

                ui.separator();

                // Extract data points
                let points: Vec<[f64; 2]> = data
                    .iter()
                    .map(|p| {
                        let x = self.x_var.extract(p);
                        let y = self.y_var.extract(p);
                        [
                            if self.log_x && x > 0.0 { x.ln() } else { x },
                            if self.log_y && y > 0.0 { y.ln() } else { y },
                        ]
                    })
                    .filter(|[x, y]| x.is_finite() && y.is_finite())
                    .collect();

                // Create the plot
                let plot = Plot::new("main_plot")
                    .legend(Legend::default());

                plot.show(ui, |plot_ui| {
                    // Scatter points
                    plot_ui.points(
                        Points::new(points.clone())
                            .name("Data")
                            .radius(self.point_size)
                            .color(Color32::from_rgb(66, 135, 245)),
                    );

                    // Linear regression line
                    if self.show_regression && points.len() >= 2 {
                        if let Some((slope, intercept)) = linear_regression(&points) {
                            let x_min = points.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
                            let x_max = points.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
                            
                            let line_points: Vec<[f64; 2]> = vec![
                                [x_min, slope * x_min + intercept],
                                [x_max, slope * x_max + intercept],
                            ];

                            plot_ui.line(
                                Line::new(line_points)
                                    .name(format!("y = {:.3}x + {:.3}", slope, intercept))
                                    .color(Color32::from_rgb(255, 100, 100))
                                    .width(2.0),
                            );
                        }
                    }
                });

                // Statistics
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(format!("N = {}", points.len()));
                    
                    if !points.is_empty() {
                        let x_vals: Vec<f64> = points.iter().map(|p| p[0]).collect();
                        let y_vals: Vec<f64> = points.iter().map(|p| p[1]).collect();
                        
                        let x_mean: f64 = x_vals.iter().sum::<f64>() / x_vals.len() as f64;
                        let y_mean: f64 = y_vals.iter().sum::<f64>() / y_vals.len() as f64;
                        
                        ui.separator();
                        ui.label(format!("X̄ = {:.3}", x_mean));
                        ui.label(format!("Ȳ = {:.3}", y_mean));
                    }
                });
            });
    }
}

/// Simple linear regression
fn linear_regression(points: &[[f64; 2]]) -> Option<(f64, f64)> {
    if points.len() < 2 {
        return None;
    }

    let n = points.len() as f64;
    let sum_x: f64 = points.iter().map(|p| p[0]).sum();
    let sum_y: f64 = points.iter().map(|p| p[1]).sum();
    let sum_xy: f64 = points.iter().map(|p| p[0] * p[1]).sum();
    let sum_x2: f64 = points.iter().map(|p| p[0] * p[0]).sum();

    let denom = n * sum_x2 - sum_x * sum_x;
    if denom.abs() < 1e-10 {
        return None;
    }

    let slope = (n * sum_xy - sum_x * sum_y) / denom;
    let intercept = (sum_y - slope * sum_x) / n;

    Some((slope, intercept))
}
