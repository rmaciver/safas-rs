//! Data export to Excel format
//!
//! Uses rust_xlsxwriter to create .xlsx files with analysis results.

use std::path::Path;
use rust_xlsxwriter::{Workbook, Format};
use anyhow::Result;

use crate::analysis::FlocProperties;
use crate::tracking::TrackedObject;
use crate::io::config::AppConfig;

/// Excel file exporter
pub struct ExcelExporter {
    workbook: Workbook,
}

impl ExcelExporter {
    /// Create a new Excel exporter
    pub fn new() -> Self {
        Self {
            workbook: Workbook::new(),
        }
    }

    /// Export floc properties to a worksheet
    pub fn export_properties(&mut self, data: &[FlocProperties], config: &AppConfig) -> Result<()> {
        let worksheet = self.workbook.add_worksheet();
        worksheet.set_name("Floc Properties")?;

        // Header format
        let header_format = Format::new()
            .set_bold();

        // Write headers
        let headers = [
            "ID",
            "Frame",
            &format!("X ({})", config.unit_string()),
            &format!("Y ({})", config.unit_string()),
            &format!("Area ({}²)", config.unit_string()),
            &format!("Perimeter ({})", config.unit_string()),
            &format!("Eq. Diameter ({})", config.unit_string()),
            "Circularity",
            "Solidity",
            "Aspect Ratio",
            "Eccentricity",
            &format!("Major Axis ({})", config.unit_string()),
            &format!("Minor Axis ({})", config.unit_string()),
            &format!("Settling Velocity ({}/s)", config.unit_string()),
        ];

        for (col, header) in headers.iter().enumerate() {
            worksheet.write_string_with_format(0, col as u16, *header, &header_format)?;
        }

        // Write data
        for (row, props) in data.iter().enumerate() {
            let row = row as u32 + 1;
            let scale = if config.calibration.enabled {
                1.0 / config.calibration.pixels_per_mm
            } else {
                1.0
            };

            worksheet.write_number(row, 0, props.id as f64)?;
            worksheet.write_number(row, 1, props.frame as f64)?;
            worksheet.write_number(row, 2, props.centroid.0 as f64 * scale as f64)?;
            worksheet.write_number(row, 3, props.centroid.1 as f64 * scale as f64)?;
            worksheet.write_number(row, 4, props.area as f64 * scale as f64 * scale as f64)?;
            worksheet.write_number(row, 5, props.perimeter as f64 * scale as f64)?;
            worksheet.write_number(row, 6, props.equivalent_diameter as f64 * scale as f64)?;
            worksheet.write_number(row, 7, props.circularity as f64)?;
            worksheet.write_number(row, 8, props.solidity as f64)?;
            worksheet.write_number(row, 9, props.aspect_ratio as f64)?;
            worksheet.write_number(row, 10, props.eccentricity as f64)?;
            worksheet.write_number(row, 11, props.major_axis_length as f64 * scale as f64)?;
            worksheet.write_number(row, 12, props.minor_axis_length as f64 * scale as f64)?;
            worksheet.write_number(row, 13, props.settling_velocity as f64 * scale as f64)?;
        }

        Ok(())
    }

    /// Export tracked objects to a worksheet
    pub fn export_tracks(&mut self, tracks: &[TrackedObject], config: &AppConfig) -> Result<()> {
        let worksheet = self.workbook.add_worksheet();
        worksheet.set_name("Tracks")?;

        let header_format = Format::new()
            .set_bold();

        // Write headers
        let headers = [
            "Track ID",
            "Start Frame",
            "End Frame",
            "Duration (frames)",
            &format!("Displacement X ({})", config.unit_string()),
            &format!("Displacement Y ({})", config.unit_string()),
            &format!("Path Length ({})", config.unit_string()),
            &format!("Avg Velocity X ({}/frame)", config.unit_string()),
            &format!("Avg Velocity Y ({}/frame)", config.unit_string()),
            "Avg Area (px²)",
        ];

        for (col, header) in headers.iter().enumerate() {
            worksheet.write_string_with_format(0, col as u16, *header, &header_format)?;
        }

        let scale = if config.calibration.enabled {
            1.0 / config.calibration.pixels_per_mm
        } else {
            1.0
        };

        // Write data
        for (row, track) in tracks.iter().enumerate() {
            let row = row as u32 + 1;
            let (dx, dy) = track.displacement().unwrap_or((0.0, 0.0));
            let (vx, vy) = track.average_velocity().unwrap_or((0.0, 0.0));

            worksheet.write_number(row, 0, track.id as f64)?;
            worksheet.write_number(row, 1, track.start_frame as f64)?;
            worksheet.write_number(row, 2, track.last_frame as f64)?;
            worksheet.write_number(row, 3, track.duration() as f64)?;
            worksheet.write_number(row, 4, dx as f64 * scale as f64)?;
            worksheet.write_number(row, 5, dy as f64 * scale as f64)?;
            worksheet.write_number(row, 6, track.path_length() as f64 * scale as f64)?;
            worksheet.write_number(row, 7, vx as f64 * scale as f64)?;
            worksheet.write_number(row, 8, vy as f64 * scale as f64)?;
            worksheet.write_number(row, 9, track.average_area() as f64)?;
        }

        Ok(())
    }

    /// Export track positions to a worksheet
    pub fn export_track_positions(&mut self, tracks: &[TrackedObject], config: &AppConfig) -> Result<()> {
        let worksheet = self.workbook.add_worksheet();
        worksheet.set_name("Track Positions")?;

        let header_format = Format::new()
            .set_bold();

        let headers = [
            "Track ID",
            "Frame",
            &format!("X ({})", config.unit_string()),
            &format!("Y ({})", config.unit_string()),
            "Area (px²)",
        ];

        for (col, header) in headers.iter().enumerate() {
            worksheet.write_string_with_format(0, col as u16, *header, &header_format)?;
        }

        let scale = if config.calibration.enabled {
            1.0 / config.calibration.pixels_per_mm
        } else {
            1.0
        };

        let mut row = 1u32;
        for track in tracks {
            for pos in &track.positions {
                worksheet.write_number(row, 0, track.id as f64)?;
                worksheet.write_number(row, 1, pos.frame as f64)?;
                worksheet.write_number(row, 2, pos.x as f64 * scale as f64)?;
                worksheet.write_number(row, 3, pos.y as f64 * scale as f64)?;
                worksheet.write_number(row, 4, pos.area as f64)?;
                row += 1;
            }
        }

        Ok(())
    }

    /// Save the workbook to a file
    pub fn save(mut self, path: &Path) -> Result<()> {
        self.workbook.save(path)?;
        Ok(())
    }
}

impl Default for ExcelExporter {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience function to export all data to an Excel file
pub fn export_to_excel<P: AsRef<Path>>(
    path: P,
    properties: &[FlocProperties],
    tracks: &[TrackedObject],
    config: &AppConfig,
) -> Result<()> {
    let mut exporter = ExcelExporter::new();
    
    if !properties.is_empty() {
        exporter.export_properties(properties, config)?;
    }
    
    if !tracks.is_empty() {
        exporter.export_tracks(tracks, config)?;
        exporter.export_track_positions(tracks, config)?;
    }
    
    exporter.save(path.as_ref())?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_export_empty() {
        let temp_file = NamedTempFile::new().unwrap();
        let config = AppConfig::default();
        
        export_to_excel(temp_file.path(), &[], &[], &config).unwrap();
    }
}
