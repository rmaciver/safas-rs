//! Image filter configurations and implementations
//!
//! Provides image processing filters optimized for floc segmentation,
//! similar to the OpenCV/scikit-image filters in the Python version.

use image::{GrayImage, ImageBuffer, Luma};
use imageproc::filter::gaussian_blur_f32;
use serde::{Deserialize, Serialize};

/// Filter configuration parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterConfig {
    // Preprocessing
    /// Gaussian blur kernel size (must be odd)
    pub blur_kernel: u32,
    
    /// Apply CLAHE (Contrast Limited Adaptive Histogram Equalization)
    pub apply_clahe: bool,
    
    /// CLAHE clip limit
    pub clahe_clip_limit: f32,
    
    /// CLAHE tile size
    pub clahe_tile_size: u32,

    // Thresholding
    /// Threshold method: "otsu", "adaptive", or "manual"
    pub threshold_method: String,
    
    /// Manual threshold value (0-255)
    pub threshold_value: u8,
    
    /// Adaptive threshold block size
    pub adaptive_block_size: u32,
    
    /// Adaptive threshold C value
    pub adaptive_c: i32,
    
    /// Invert the binary image
    pub invert: bool,

    // Morphological operations
    /// Morphological opening kernel size
    pub morph_open_size: u32,
    
    /// Morphological closing kernel size
    pub morph_close_size: u32,
    
    /// Erosion kernel size
    pub morph_erode_size: u32,
    
    /// Dilation kernel size
    pub morph_dilate_size: u32,

    // Size filtering
    /// Minimum object area in pixels
    pub min_area: u32,
    
    /// Maximum object area in pixels
    pub max_area: u32,
    
    /// Minimum circularity (0-1)
    pub min_circularity: f32,
    
    /// Maximum circularity (0-1)
    pub max_circularity: f32,
}

impl Default for FilterConfig {
    fn default() -> Self {
        Self {
            blur_kernel: 5,
            apply_clahe: true,
            clahe_clip_limit: 2.0,
            clahe_tile_size: 8,
            threshold_method: "otsu".to_string(),
            threshold_value: 128,
            adaptive_block_size: 11,
            adaptive_c: 2,
            invert: true, // Typically flocs are dark on light background
            morph_open_size: 3,
            morph_close_size: 3,
            morph_erode_size: 0,
            morph_dilate_size: 0,
            min_area: 100,
            max_area: 100000,
            min_circularity: 0.0,
            max_circularity: 1.0,
        }
    }
}

/// Image filter pipeline
pub struct FilterPipeline {
    config: FilterConfig,
}

impl FilterPipeline {
    pub fn new(config: FilterConfig) -> Self {
        Self { config }
    }

    /// Apply the complete filter pipeline to a grayscale image
    pub fn apply(&self, img: &GrayImage) -> GrayImage {
        let mut result = img.clone();

        // 1. Gaussian blur
        if self.config.blur_kernel > 0 {
            let sigma = self.config.blur_kernel as f32 / 3.0;
            result = gaussian_blur_f32(&result, sigma);
        }

        // 2. CLAHE (simplified version - full CLAHE would need more implementation)
        if self.config.apply_clahe {
            result = apply_simple_contrast_stretch(&result);
        }

        // 3. Thresholding
        result = match self.config.threshold_method.as_str() {
            "otsu" => otsu_threshold(&result),
            "adaptive" => adaptive_threshold(
                &result,
                self.config.adaptive_block_size,
                self.config.adaptive_c,
            ),
            "manual" => manual_threshold(&result, self.config.threshold_value),
            _ => otsu_threshold(&result),
        };

        // 4. Invert if needed
        if self.config.invert {
            result = invert_image(&result);
        }

        // 5. Morphological operations (simplified implementations)
        if self.config.morph_open_size > 0 {
            result = morphological_open(&result, self.config.morph_open_size as u8);
        }

        if self.config.morph_close_size > 0 {
            result = morphological_close(&result, self.config.morph_close_size as u8);
        }

        if self.config.morph_erode_size > 0 {
            result = erode(&result, self.config.morph_erode_size as u8);
        }

        if self.config.morph_dilate_size > 0 {
            result = dilate(&result, self.config.morph_dilate_size as u8);
        }

        result
    }

    /// Get the current configuration
    pub fn config(&self) -> &FilterConfig {
        &self.config
    }

    /// Update the configuration
    pub fn set_config(&mut self, config: FilterConfig) {
        self.config = config;
    }
}

/// Apply Otsu's thresholding method
pub fn otsu_threshold(img: &GrayImage) -> GrayImage {
    // Calculate histogram
    let mut histogram = [0u32; 256];
    for pixel in img.pixels() {
        histogram[pixel.0[0] as usize] += 1;
    }

    let total = img.width() * img.height();
    let mut sum: f64 = 0.0;
    for (i, &count) in histogram.iter().enumerate() {
        sum += i as f64 * count as f64;
    }

    let mut sum_b: f64 = 0.0;
    let mut w_b: u32 = 0;
    let mut max_variance: f64 = 0.0;
    let mut threshold: u8 = 0;

    for (i, &count) in histogram.iter().enumerate() {
        w_b += count;
        if w_b == 0 {
            continue;
        }

        let w_f = total - w_b;
        if w_f == 0 {
            break;
        }

        sum_b += i as f64 * count as f64;

        let m_b = sum_b / w_b as f64;
        let m_f = (sum - sum_b) / w_f as f64;

        let variance = w_b as f64 * w_f as f64 * (m_b - m_f) * (m_b - m_f);

        if variance > max_variance {
            max_variance = variance;
            threshold = i as u8;
        }
    }

    manual_threshold(img, threshold)
}

/// Apply manual threshold
pub fn manual_threshold(img: &GrayImage, threshold: u8) -> GrayImage {
    ImageBuffer::from_fn(img.width(), img.height(), |x, y| {
        if img.get_pixel(x, y).0[0] > threshold {
            Luma([255u8])
        } else {
            Luma([0u8])
        }
    })
}

/// Apply adaptive threshold (simplified mean-based version)
pub fn adaptive_threshold(img: &GrayImage, block_size: u32, c: i32) -> GrayImage {
    let half_block = (block_size / 2) as i32;
    let width = img.width() as i32;
    let height = img.height() as i32;

    ImageBuffer::from_fn(img.width(), img.height(), |x, y| {
        let x = x as i32;
        let y = y as i32;

        // Calculate local mean
        let mut sum: i32 = 0;
        let mut count: i32 = 0;

        for dy in -half_block..=half_block {
            for dx in -half_block..=half_block {
                let nx = x + dx;
                let ny = y + dy;
                if nx >= 0 && nx < width && ny >= 0 && ny < height {
                    sum += img.get_pixel(nx as u32, ny as u32).0[0] as i32;
                    count += 1;
                }
            }
        }

        let local_mean = sum / count - c;
        let pixel_value = img.get_pixel(x as u32, y as u32).0[0] as i32;

        if pixel_value > local_mean {
            Luma([255u8])
        } else {
            Luma([0u8])
        }
    })
}

/// Invert a binary image
pub fn invert_image(img: &GrayImage) -> GrayImage {
    ImageBuffer::from_fn(img.width(), img.height(), |x, y| {
        Luma([255 - img.get_pixel(x, y).0[0]])
    })
}

/// Apply simple contrast stretching (simplified CLAHE alternative)
pub fn apply_simple_contrast_stretch(img: &GrayImage) -> GrayImage {
    let mut min_val = 255u8;
    let mut max_val = 0u8;

    for pixel in img.pixels() {
        let val = pixel.0[0];
        if val < min_val {
            min_val = val;
        }
        if val > max_val {
            max_val = val;
        }
    }

    let range = (max_val - min_val) as f32;
    if range < 1.0 {
        return img.clone();
    }

    ImageBuffer::from_fn(img.width(), img.height(), |x, y| {
        let val = img.get_pixel(x, y).0[0];
        let stretched = ((val - min_val) as f32 / range * 255.0) as u8;
        Luma([stretched])
    })
}

/// Simple erosion operation
pub fn erode(img: &GrayImage, kernel_size: u8) -> GrayImage {
    let half = kernel_size as i32 / 2;
    let width = img.width() as i32;
    let height = img.height() as i32;

    ImageBuffer::from_fn(img.width(), img.height(), |x, y| {
        let x = x as i32;
        let y = y as i32;
        let mut min_val = 255u8;

        for dy in -half..=half {
            for dx in -half..=half {
                let nx = x + dx;
                let ny = y + dy;
                if nx >= 0 && nx < width && ny >= 0 && ny < height {
                    let val = img.get_pixel(nx as u32, ny as u32).0[0];
                    if val < min_val {
                        min_val = val;
                    }
                }
            }
        }

        Luma([min_val])
    })
}

/// Simple dilation operation
pub fn dilate(img: &GrayImage, kernel_size: u8) -> GrayImage {
    let half = kernel_size as i32 / 2;
    let width = img.width() as i32;
    let height = img.height() as i32;

    ImageBuffer::from_fn(img.width(), img.height(), |x, y| {
        let x = x as i32;
        let y = y as i32;
        let mut max_val = 0u8;

        for dy in -half..=half {
            for dx in -half..=half {
                let nx = x + dx;
                let ny = y + dy;
                if nx >= 0 && nx < width && ny >= 0 && ny < height {
                    let val = img.get_pixel(nx as u32, ny as u32).0[0];
                    if val > max_val {
                        max_val = val;
                    }
                }
            }
        }

        Luma([max_val])
    })
}

/// Morphological opening (erosion followed by dilation)
pub fn morphological_open(img: &GrayImage, kernel_size: u8) -> GrayImage {
    let eroded = erode(img, kernel_size);
    dilate(&eroded, kernel_size)
}

/// Morphological closing (dilation followed by erosion)
pub fn morphological_close(img: &GrayImage, kernel_size: u8) -> GrayImage {
    let dilated = dilate(img, kernel_size);
    erode(&dilated, kernel_size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = FilterConfig::default();
        assert_eq!(config.blur_kernel, 5);
        assert!(config.apply_clahe);
        assert_eq!(config.threshold_method, "otsu");
    }

    #[test]
    fn test_otsu_threshold() {
        let img: GrayImage = ImageBuffer::from_fn(100, 100, |x, _| {
            if x < 50 { Luma([50]) } else { Luma([200]) }
        });
        
        let result = otsu_threshold(&img);
        
        // Check that the image is binary
        for pixel in result.pixels() {
            assert!(pixel.0[0] == 0 || pixel.0[0] == 255);
        }
    }
}
