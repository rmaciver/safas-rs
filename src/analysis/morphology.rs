//! Morphological analysis of detected objects

use crate::image::contours::Contour;
use crate::image::segmentation::RegionProps;
use super::FlocProperties;

/// Calculate morphological properties from a contour
pub fn calculate_morphology(
    contour: &Contour,
    region: &RegionProps,
    id: u32,
    frame: usize,
) -> FlocProperties {
    let mut props = FlocProperties::new(id, frame);

    // Basic properties from region
    props.centroid = region.centroid;
    props.bbox = region.bbox;
    props.area = region.area;
    props.perimeter = region.perimeter;

    // Contour-based properties
    props.convex_area = contour.convex_hull().area() as f32;
    
    // Calculate ellipse fit (simplified using image moments)
    let moments = calculate_moments(&region.coords);
    let (major, minor, angle) = fit_ellipse(&moments, region.area);
    
    props.major_axis_length = major;
    props.minor_axis_length = minor;
    props.orientation = angle;

    // Calculate derived properties
    props.calculate_derived();

    props
}

/// Image moments for shape analysis
#[derive(Debug, Clone, Default)]
pub struct Moments {
    pub m00: f64, // Area
    pub m10: f64, // First moment x
    pub m01: f64, // First moment y
    pub m20: f64, // Second moment xx
    pub m02: f64, // Second moment yy
    pub m11: f64, // Second moment xy
    // Central moments
    pub mu20: f64,
    pub mu02: f64,
    pub mu11: f64,
}

/// Calculate image moments from pixel coordinates
pub fn calculate_moments(coords: &[(u32, u32)]) -> Moments {
    let mut m = Moments::default();

    if coords.is_empty() {
        return m;
    }

    for &(x, y) in coords {
        let x = x as f64;
        let y = y as f64;

        m.m00 += 1.0;
        m.m10 += x;
        m.m01 += y;
        m.m20 += x * x;
        m.m02 += y * y;
        m.m11 += x * y;
    }

    // Calculate centroid
    let cx = m.m10 / m.m00;
    let cy = m.m01 / m.m00;

    // Calculate central moments
    m.mu20 = m.m20 - m.m10 * cx;
    m.mu02 = m.m02 - m.m01 * cy;
    m.mu11 = m.m11 - m.m10 * cy;

    m
}

/// Fit an ellipse to the moments and return (major_axis, minor_axis, orientation)
pub fn fit_ellipse(moments: &Moments, area: u32) -> (f32, f32, f32) {
    if moments.m00 < 1.0 || area == 0 {
        return (0.0, 0.0, 0.0);
    }

    // Normalized central moments
    let mu20 = moments.mu20 / moments.m00;
    let mu02 = moments.mu02 / moments.m00;
    let mu11 = moments.mu11 / moments.m00;

    // Calculate orientation
    let theta = 0.5 * (2.0 * mu11).atan2(mu20 - mu02);

    // Calculate eigenvalues of the covariance matrix
    let common = ((mu20 - mu02).powi(2) + 4.0 * mu11.powi(2)).sqrt();
    let lambda1 = 0.5 * (mu20 + mu02 + common);
    let lambda2 = 0.5 * (mu20 + mu02 - common);

    // Major and minor axis lengths
    // For an ellipse with semi-axes a and b:
    // lambda1 = a^2/4, lambda2 = b^2/4
    let major = 4.0 * lambda1.max(0.0).sqrt();
    let minor = 4.0 * lambda2.max(0.0).sqrt();

    (major as f32, minor as f32, theta as f32)
}

/// Calculate Hu moments for shape matching (rotation/scale invariant)
pub fn hu_moments(moments: &Moments) -> [f64; 7] {
    let mut hu = [0.0f64; 7];

    if moments.m00 < 1.0 {
        return hu;
    }

    // Normalized central moments
    let n20 = moments.mu20 / moments.m00.powf(2.0);
    let n02 = moments.mu02 / moments.m00.powf(2.0);
    let n11 = moments.mu11 / moments.m00.powf(2.0);

    // Hu moments (first 3)
    hu[0] = n20 + n02;
    hu[1] = (n20 - n02).powi(2) + 4.0 * n11.powi(2);
    hu[2] = (n20 - 3.0 * n02).powi(2) + (3.0 * n20 - n02).powi(2);

    // The remaining Hu moments require third-order central moments
    // which we don't compute here for simplicity

    hu
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_moments() {
        // Simple 3x3 square centered at (1, 1)
        let coords = vec![
            (0, 0), (1, 0), (2, 0),
            (0, 1), (1, 1), (2, 1),
            (0, 2), (1, 2), (2, 2),
        ];

        let moments = calculate_moments(&coords);

        assert_eq!(moments.m00, 9.0);
        assert!((moments.m10 / moments.m00 - 1.0).abs() < 0.01); // centroid x
        assert!((moments.m01 / moments.m00 - 1.0).abs() < 0.01); // centroid y
    }

    #[test]
    fn test_fit_ellipse_square() {
        let coords = vec![
            (0, 0), (1, 0), (2, 0),
            (0, 1), (1, 1), (2, 1),
            (0, 2), (1, 2), (2, 2),
        ];

        let moments = calculate_moments(&coords);
        let (major, minor, _angle) = fit_ellipse(&moments, 9);

        // For a square, major and minor axes should be similar
        assert!(major > 0.0);
        assert!(minor > 0.0);
        assert!((major / minor - 1.0).abs() < 0.5);
    }
}
