//! Image segmentation for floc detection

use image::{GrayImage, Luma};
use std::collections::VecDeque;

/// Connected component labeling result
#[derive(Debug, Clone)]
pub struct LabeledImage {
    /// Label map (0 = background, 1+ = object labels)
    pub labels: Vec<u32>,
    /// Image width
    pub width: u32,
    /// Image height
    pub height: u32,
    /// Number of labeled objects (excluding background)
    pub num_labels: u32,
}

impl LabeledImage {
    /// Get label at position
    pub fn get(&self, x: u32, y: u32) -> u32 {
        self.labels[(y * self.width + x) as usize]
    }

    /// Get all pixels belonging to a label
    pub fn get_pixels(&self, label: u32) -> Vec<(u32, u32)> {
        let mut pixels = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x, y) == label {
                    pixels.push((x, y));
                }
            }
        }
        pixels
    }
}

/// Segment a binary image using connected component labeling
pub fn segment_image(binary: &GrayImage) -> LabeledImage {
    let width = binary.width();
    let height = binary.height();
    let mut labels = vec![0u32; (width * height) as usize];
    let mut current_label = 0u32;

    for y in 0..height {
        for x in 0..width {
            let idx = (y * width + x) as usize;
            
            // Skip if already labeled or background
            if labels[idx] != 0 || binary.get_pixel(x, y).0[0] == 0 {
                continue;
            }

            // New object found - flood fill
            current_label += 1;
            flood_fill(binary, &mut labels, x, y, current_label, width, height);
        }
    }

    LabeledImage {
        labels,
        width,
        height,
        num_labels: current_label,
    }
}

/// Flood fill algorithm for connected component labeling
fn flood_fill(
    binary: &GrayImage,
    labels: &mut [u32],
    start_x: u32,
    start_y: u32,
    label: u32,
    width: u32,
    height: u32,
) {
    let mut queue = VecDeque::new();
    queue.push_back((start_x, start_y));

    while let Some((x, y)) = queue.pop_front() {
        let idx = (y * width + x) as usize;

        // Skip if out of bounds, already labeled, or background
        if labels[idx] != 0 || binary.get_pixel(x, y).0[0] == 0 {
            continue;
        }

        labels[idx] = label;

        // Add neighbors (4-connectivity)
        if x > 0 {
            queue.push_back((x - 1, y));
        }
        if x < width - 1 {
            queue.push_back((x + 1, y));
        }
        if y > 0 {
            queue.push_back((x, y - 1));
        }
        if y < height - 1 {
            queue.push_back((x, y + 1));
        }
    }
}

/// Region properties for a labeled object
#[derive(Debug, Clone)]
pub struct RegionProps {
    /// Object label
    pub label: u32,
    /// Bounding box (x, y, width, height)
    pub bbox: (u32, u32, u32, u32),
    /// Centroid (x, y)
    pub centroid: (f32, f32),
    /// Area in pixels
    pub area: u32,
    /// Perimeter in pixels
    pub perimeter: f32,
    /// All pixels in the region
    pub coords: Vec<(u32, u32)>,
}

/// Calculate region properties for all labeled objects
pub fn regionprops(labeled: &LabeledImage) -> Vec<RegionProps> {
    let mut props = Vec::new();

    for label in 1..=labeled.num_labels {
        let coords = labeled.get_pixels(label);
        if coords.is_empty() {
            continue;
        }

        // Calculate bounding box
        let min_x = coords.iter().map(|&(x, _)| x).min().unwrap();
        let max_x = coords.iter().map(|&(x, _)| x).max().unwrap();
        let min_y = coords.iter().map(|&(_, y)| y).min().unwrap();
        let max_y = coords.iter().map(|&(_, y)| y).max().unwrap();

        // Calculate centroid
        let sum_x: u32 = coords.iter().map(|&(x, _)| x).sum();
        let sum_y: u32 = coords.iter().map(|&(_, y)| y).sum();
        let area = coords.len() as u32;
        let centroid = (
            sum_x as f32 / area as f32,
            sum_y as f32 / area as f32,
        );

        // Calculate perimeter (simplified - count boundary pixels)
        let perimeter = calculate_perimeter(labeled, label);

        props.push(RegionProps {
            label,
            bbox: (min_x, min_y, max_x - min_x + 1, max_y - min_y + 1),
            centroid,
            area,
            perimeter,
            coords,
        });
    }

    props
}

/// Calculate perimeter of a labeled region
fn calculate_perimeter(labeled: &LabeledImage, label: u32) -> f32 {
    let mut perimeter = 0.0f32;

    for y in 0..labeled.height {
        for x in 0..labeled.width {
            if labeled.get(x, y) != label {
                continue;
            }

            // Check 4-neighbors
            let mut is_boundary = false;
            
            if x == 0 || labeled.get(x - 1, y) != label {
                is_boundary = true;
            }
            if x == labeled.width - 1 || labeled.get(x + 1, y) != label {
                is_boundary = true;
            }
            if y == 0 || labeled.get(x, y - 1) != label {
                is_boundary = true;
            }
            if y == labeled.height - 1 || labeled.get(x, y + 1) != label {
                is_boundary = true;
            }

            if is_boundary {
                perimeter += 1.0;
            }
        }
    }

    perimeter
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::ImageBuffer;

    #[test]
    fn test_segment_single_blob() {
        // Create a simple image with one blob
        let img: GrayImage = ImageBuffer::from_fn(10, 10, |x, y| {
            if x >= 3 && x <= 6 && y >= 3 && y <= 6 {
                Luma([255])
            } else {
                Luma([0])
            }
        });

        let labeled = segment_image(&img);
        assert_eq!(labeled.num_labels, 1);
    }

    #[test]
    fn test_segment_two_blobs() {
        // Create an image with two separate blobs
        let img: GrayImage = ImageBuffer::from_fn(20, 10, |x, y| {
            if (x >= 1 && x <= 4 && y >= 1 && y <= 4) ||
               (x >= 15 && x <= 18 && y >= 1 && y <= 4) {
                Luma([255])
            } else {
                Luma([0])
            }
        });

        let labeled = segment_image(&img);
        assert_eq!(labeled.num_labels, 2);
    }
}
