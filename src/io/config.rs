//! Configuration management

use serde::{Deserialize, Serialize};
use std::path::Path;
use anyhow::Result;

use crate::image::filters::FilterConfig;
use crate::tracking::TrackingConfig;

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Filter configuration
    pub filters: FilterConfig,
    
    /// Tracking configuration
    pub tracking: TrackingConfig,
    
    /// Video settings
    pub video: VideoConfig,
    
    /// Output settings
    pub output: OutputConfig,
    
    /// Calibration settings
    pub calibration: CalibrationConfig,
}

/// Video-related settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoConfig {
    /// Frames per second (for velocity calculation)
    pub fps: f32,
    
    /// Start frame for analysis
    pub start_frame: usize,
    
    /// End frame for analysis (0 = end of video)
    pub end_frame: usize,
    
    /// Frame step interval
    pub step: usize,
}

/// Output settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    /// Base output directory
    pub base_dir: String,
    
    /// Auto-generate output filename
    pub auto_name: bool,
    
    /// Output format
    pub format: String,
}

/// Calibration settings for converting pixels to physical units
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibrationConfig {
    /// Pixels per millimeter
    pub pixels_per_mm: f32,
    
    /// Whether calibration is enabled
    pub enabled: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            filters: FilterConfig::default(),
            tracking: TrackingConfig::default(),
            video: VideoConfig::default(),
            output: OutputConfig::default(),
            calibration: CalibrationConfig::default(),
        }
    }
}

impl Default for VideoConfig {
    fn default() -> Self {
        Self {
            fps: 30.0,
            start_frame: 0,
            end_frame: 0,
            step: 1,
        }
    }
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            base_dir: String::new(),
            auto_name: true,
            format: "xlsx".to_string(),
        }
    }
}

impl Default for CalibrationConfig {
    fn default() -> Self {
        Self {
            pixels_per_mm: 1.0,
            enabled: false,
        }
    }
}

impl AppConfig {
    /// Load configuration from a YAML file
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self> {
        let contents = std::fs::read_to_string(path)?;
        let config: AppConfig = serde_yaml::from_str(&contents)?;
        Ok(config)
    }

    /// Save configuration to a YAML file
    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let contents = serde_yaml::to_string(self)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    /// Convert pixels to millimeters
    pub fn pixels_to_mm(&self, pixels: f32) -> f32 {
        if self.calibration.enabled && self.calibration.pixels_per_mm > 0.0 {
            pixels / self.calibration.pixels_per_mm
        } else {
            pixels
        }
    }

    /// Get the unit string based on calibration
    pub fn unit_string(&self) -> &str {
        if self.calibration.enabled {
            "mm"
        } else {
            "px"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.video.fps, 30.0);
        assert!(!config.calibration.enabled);
    }

    #[test]
    fn test_save_load_config() {
        let config = AppConfig::default();
        let temp_file = NamedTempFile::new().unwrap();
        
        config.save(temp_file.path()).unwrap();
        let loaded = AppConfig::load(temp_file.path()).unwrap();
        
        assert_eq!(config.video.fps, loaded.video.fps);
    }
}
