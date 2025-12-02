//! Floc properties data structure

use serde::{Deserialize, Serialize};

/// Properties of a detected floc (aggregate particle)
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FlocProperties {
    /// Unique identifier
    pub id: u32,
    
    /// Frame number where this floc was detected
    pub frame: usize,
    
    /// Centroid position (x, y) in pixels
    pub centroid: (f32, f32),
    
    /// Bounding box (x, y, width, height)
    pub bbox: (u32, u32, u32, u32),
    
    /// Area in pixels squared
    pub area: u32,
    
    /// Perimeter in pixels
    pub perimeter: f32,
    
    /// Equivalent circular diameter = sqrt(4 * area / pi)
    pub equivalent_diameter: f32,
    
    /// Circularity = 4 * pi * area / perimeter^2 (1.0 = perfect circle)
    pub circularity: f32,
    
    /// Solidity = area / convex_area
    pub solidity: f32,
    
    /// Convex area (area of convex hull)
    pub convex_area: f32,
    
    /// Aspect ratio = major_axis / minor_axis
    pub aspect_ratio: f32,
    
    /// Eccentricity (0 = circle, 1 = line)
    pub eccentricity: f32,
    
    /// Length of the major axis of the fitted ellipse
    pub major_axis_length: f32,
    
    /// Length of the minor axis of the fitted ellipse
    pub minor_axis_length: f32,
    
    /// Orientation of major axis in radians
    pub orientation: f32,
    
    /// Settling velocity in pixels per frame (or per second if fps is known)
    pub settling_velocity: f32,
    
    /// Mean intensity (grayscale value) if available
    pub mean_intensity: f32,
    
    /// Standard deviation of intensity
    pub std_intensity: f32,
    
    /// Minimum intensity
    pub min_intensity: u8,
    
    /// Maximum intensity
    pub max_intensity: u8,
}

impl FlocProperties {
    /// Create a new FlocProperties with default values
    pub fn new(id: u32, frame: usize) -> Self {
        Self {
            id,
            frame,
            ..Default::default()
        }
    }

    /// Calculate derived properties from basic measurements
    pub fn calculate_derived(&mut self) {
        // Equivalent diameter
        if self.area > 0 {
            self.equivalent_diameter = (4.0 * self.area as f32 / std::f32::consts::PI).sqrt();
        }

        // Circularity
        if self.perimeter > 0.0 {
            self.circularity = 4.0 * std::f32::consts::PI * self.area as f32 
                / (self.perimeter * self.perimeter);
            self.circularity = self.circularity.clamp(0.0, 1.0);
        }

        // Solidity
        if self.convex_area > 0.0 {
            self.solidity = self.area as f32 / self.convex_area;
            self.solidity = self.solidity.clamp(0.0, 1.0);
        }

        // Aspect ratio
        if self.minor_axis_length > 0.0 {
            self.aspect_ratio = self.major_axis_length / self.minor_axis_length;
        }

        // Eccentricity
        if self.major_axis_length > 0.0 {
            let c = ((self.major_axis_length / 2.0).powi(2) 
                   - (self.minor_axis_length / 2.0).powi(2)).sqrt();
            self.eccentricity = c / (self.major_axis_length / 2.0);
            self.eccentricity = self.eccentricity.clamp(0.0, 1.0);
        }
    }

    /// Get a summary string
    pub fn summary(&self) -> String {
        format!(
            "Floc #{} @ frame {}: d={:.1}px, area={}px², circ={:.2}, vel={:.2}px/f",
            self.id,
            self.frame,
            self.equivalent_diameter,
            self.area,
            self.circularity,
            self.settling_velocity
        )
    }
}

/// Statistics for a collection of floc properties
#[derive(Debug, Clone, Default)]
pub struct FlocStatistics {
    pub count: usize,
    pub mean_diameter: f32,
    pub std_diameter: f32,
    pub min_diameter: f32,
    pub max_diameter: f32,
    pub mean_velocity: f32,
    pub std_velocity: f32,
    pub mean_circularity: f32,
    pub mean_solidity: f32,
}

impl FlocStatistics {
    /// Calculate statistics from a slice of floc properties
    pub fn from_properties(props: &[FlocProperties]) -> Self {
        if props.is_empty() {
            return Self::default();
        }

        let n = props.len() as f32;

        // Diameter statistics
        let diameters: Vec<f32> = props.iter().map(|p| p.equivalent_diameter).collect();
        let mean_diameter = diameters.iter().sum::<f32>() / n;
        let std_diameter = (diameters.iter()
            .map(|d| (d - mean_diameter).powi(2))
            .sum::<f32>() / n).sqrt();
        let min_diameter = diameters.iter().cloned().fold(f32::INFINITY, f32::min);
        let max_diameter = diameters.iter().cloned().fold(f32::NEG_INFINITY, f32::max);

        // Velocity statistics
        let velocities: Vec<f32> = props.iter().map(|p| p.settling_velocity).collect();
        let mean_velocity = velocities.iter().sum::<f32>() / n;
        let std_velocity = (velocities.iter()
            .map(|v| (v - mean_velocity).powi(2))
            .sum::<f32>() / n).sqrt();

        // Other mean values
        let mean_circularity = props.iter().map(|p| p.circularity).sum::<f32>() / n;
        let mean_solidity = props.iter().map(|p| p.solidity).sum::<f32>() / n;

        Self {
            count: props.len(),
            mean_diameter,
            std_diameter,
            min_diameter,
            max_diameter,
            mean_velocity,
            std_velocity,
            mean_circularity,
            mean_solidity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_floc_properties_default() {
        let props = FlocProperties::default();
        assert_eq!(props.id, 0);
        assert_eq!(props.area, 0);
    }

    #[test]
    fn test_calculate_derived() {
        let mut props = FlocProperties {
            area: 100,
            perimeter: 36.0, // Roughly a square with area 100
            convex_area: 100.0,
            major_axis_length: 12.0,
            minor_axis_length: 10.0,
            ..Default::default()
        };

        props.calculate_derived();

        assert!(props.equivalent_diameter > 0.0);
        assert!(props.circularity > 0.0 && props.circularity <= 1.0);
        assert!(props.solidity > 0.0 && props.solidity <= 1.0);
        assert!(props.aspect_ratio >= 1.0);
    }

    #[test]
    fn test_statistics() {
        let props = vec![
            FlocProperties {
                equivalent_diameter: 10.0,
                settling_velocity: 1.0,
                circularity: 0.8,
                solidity: 0.9,
                ..Default::default()
            },
            FlocProperties {
                equivalent_diameter: 20.0,
                settling_velocity: 2.0,
                circularity: 0.7,
                solidity: 0.85,
                ..Default::default()
            },
        ];

        let stats = FlocStatistics::from_properties(&props);

        assert_eq!(stats.count, 2);
        assert!((stats.mean_diameter - 15.0).abs() < 0.01);
        assert!((stats.mean_velocity - 1.5).abs() < 0.01);
    }
}
