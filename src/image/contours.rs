//! Contour detection and analysis

use image::GrayImage;

/// A contour is a list of boundary points
#[derive(Debug, Clone)]
pub struct Contour {
    /// Points along the contour (x, y)
    pub points: Vec<(i32, i32)>,
    /// Is this an outer contour (vs hole)
    pub is_outer: bool,
    /// Parent contour index (for hierarchy)
    pub parent: Option<usize>,
}

impl Contour {
    /// Calculate contour area using shoelace formula
    pub fn area(&self) -> f64 {
        if self.points.len() < 3 {
            return 0.0;
        }

        let mut area: f64 = 0.0;
        let n = self.points.len();

        for i in 0..n {
            let j = (i + 1) % n;
            area += self.points[i].0 as f64 * self.points[j].1 as f64;
            area -= self.points[j].0 as f64 * self.points[i].1 as f64;
        }

        (area.abs() / 2.0)
    }

    /// Calculate contour perimeter (arc length)
    pub fn perimeter(&self) -> f64 {
        if self.points.len() < 2 {
            return 0.0;
        }

        let mut perim: f64 = 0.0;
        let n = self.points.len();

        for i in 0..n {
            let j = (i + 1) % n;
            let dx = (self.points[j].0 - self.points[i].0) as f64;
            let dy = (self.points[j].1 - self.points[i].1) as f64;
            perim += (dx * dx + dy * dy).sqrt();
        }

        perim
    }

    /// Calculate bounding rectangle
    pub fn bounding_rect(&self) -> (i32, i32, i32, i32) {
        if self.points.is_empty() {
            return (0, 0, 0, 0);
        }

        let min_x = self.points.iter().map(|p| p.0).min().unwrap();
        let max_x = self.points.iter().map(|p| p.0).max().unwrap();
        let min_y = self.points.iter().map(|p| p.1).min().unwrap();
        let max_y = self.points.iter().map(|p| p.1).max().unwrap();

        (min_x, min_y, max_x - min_x + 1, max_y - min_y + 1)
    }

    /// Calculate centroid
    pub fn centroid(&self) -> (f64, f64) {
        if self.points.is_empty() {
            return (0.0, 0.0);
        }

        let sum_x: i32 = self.points.iter().map(|p| p.0).sum();
        let sum_y: i32 = self.points.iter().map(|p| p.1).sum();
        let n = self.points.len() as f64;

        (sum_x as f64 / n, sum_y as f64 / n)
    }

    /// Calculate circularity (4 * pi * area / perimeter^2)
    pub fn circularity(&self) -> f64 {
        let area = self.area();
        let perim = self.perimeter();

        if perim < 1e-10 {
            return 0.0;
        }

        4.0 * std::f64::consts::PI * area / (perim * perim)
    }

    /// Calculate convex hull using Graham scan
    pub fn convex_hull(&self) -> Contour {
        if self.points.len() < 3 {
            return self.clone();
        }

        let mut points = self.points.clone();
        
        // Find bottom-most point (and leftmost if tie)
        let start_idx = points.iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                a.1.cmp(&b.1).then(a.0.cmp(&b.0))
            })
            .map(|(i, _)| i)
            .unwrap();

        points.swap(0, start_idx);
        let start = points[0];

        // Sort by polar angle
        points[1..].sort_by(|a, b| {
            let cross = cross_product(start, *a, *b);
            if cross == 0 {
                // Collinear - sort by distance
                let dist_a = sq_dist(start, *a);
                let dist_b = sq_dist(start, *b);
                dist_a.cmp(&dist_b)
            } else if cross > 0 {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            }
        });

        // Build hull
        let mut hull = Vec::new();
        for point in points {
            while hull.len() > 1 {
                let top = hull[hull.len() - 1];
                let next_to_top = hull[hull.len() - 2];
                if cross_product(next_to_top, top, point) <= 0 {
                    hull.pop();
                } else {
                    break;
                }
            }
            hull.push(point);
        }

        Contour {
            points: hull,
            is_outer: true,
            parent: None,
        }
    }

    /// Calculate solidity (area / convex_area)
    pub fn solidity(&self) -> f64 {
        let area = self.area();
        let convex_area = self.convex_hull().area();

        if convex_area < 1e-10 {
            return 0.0;
        }

        area / convex_area
    }
}

/// Cross product of vectors OA and OB
fn cross_product(o: (i32, i32), a: (i32, i32), b: (i32, i32)) -> i64 {
    (a.0 as i64 - o.0 as i64) * (b.1 as i64 - o.1 as i64)
        - (a.1 as i64 - o.1 as i64) * (b.0 as i64 - o.0 as i64)
}

/// Squared distance between two points
fn sq_dist(a: (i32, i32), b: (i32, i32)) -> i64 {
    let dx = (b.0 - a.0) as i64;
    let dy = (b.1 - a.1) as i64;
    dx * dx + dy * dy
}

/// Find contours in a binary image using border following
pub fn find_contours(binary: &GrayImage) -> Vec<Contour> {
    let width = binary.width() as i32;
    let height = binary.height() as i32;
    let mut visited = vec![false; (width * height) as usize];
    let mut contours = Vec::new();

    // Direction vectors for 8-connectivity (clockwise from right)
    let dx = [1, 1, 0, -1, -1, -1, 0, 1];
    let dy = [0, 1, 1, 1, 0, -1, -1, -1];

    for y in 0..height {
        for x in 0..width {
            let idx = (y * width + x) as usize;

            // Skip if visited or background
            if visited[idx] {
                continue;
            }

            let pixel = binary.get_pixel(x as u32, y as u32).0[0];
            if pixel == 0 {
                continue;
            }

            // Check if this is a boundary pixel
            let mut is_boundary = false;
            if x == 0 || y == 0 || x == width - 1 || y == height - 1 {
                is_boundary = true;
            } else {
                for d in 0..8 {
                    let nx = x + dx[d];
                    let ny = y + dy[d];
                    if binary.get_pixel(nx as u32, ny as u32).0[0] == 0 {
                        is_boundary = true;
                        break;
                    }
                }
            }

            if !is_boundary {
                continue;
            }

            // Trace the contour
            let contour = trace_contour(binary, x, y, &dx, &dy, &mut visited);
            if !contour.is_empty() {
                contours.push(Contour {
                    points: contour,
                    is_outer: true,
                    parent: None,
                });
            }
        }
    }

    contours
}

/// Trace a contour starting from a boundary pixel
fn trace_contour(
    binary: &GrayImage,
    start_x: i32,
    start_y: i32,
    dx: &[i32],
    dy: &[i32],
    visited: &mut [bool],
) -> Vec<(i32, i32)> {
    let width = binary.width() as i32;
    let height = binary.height() as i32;
    let mut contour = Vec::new();
    let mut x = start_x;
    let mut y = start_y;
    let mut dir = 0; // Start looking right

    loop {
        contour.push((x, y));
        let idx = (y * width + x) as usize;
        visited[idx] = true;

        // Find next boundary pixel
        let mut found = false;
        for i in 0..8 {
            let check_dir = (dir + 6 + i) % 8; // Start from dir - 2
            let nx = x + dx[check_dir];
            let ny = y + dy[check_dir];

            if nx < 0 || ny < 0 || nx >= width || ny >= height {
                continue;
            }

            if binary.get_pixel(nx as u32, ny as u32).0[0] > 0 {
                x = nx;
                y = ny;
                dir = check_dir;
                found = true;
                break;
            }
        }

        if !found || (x == start_x && y == start_y && contour.len() > 1) {
            break;
        }

        // Prevent infinite loops
        if contour.len() > (width * height) as usize {
            break;
        }
    }

    contour
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contour_area() {
        // Square contour
        let contour = Contour {
            points: vec![(0, 0), (10, 0), (10, 10), (0, 10)],
            is_outer: true,
            parent: None,
        };
        
        let area = contour.area();
        assert!((area - 100.0).abs() < 0.01);
    }

    #[test]
    fn test_contour_circularity() {
        // Square should have circularity < 1
        let contour = Contour {
            points: vec![(0, 0), (10, 0), (10, 10), (0, 10)],
            is_outer: true,
            parent: None,
        };
        
        let circ = contour.circularity();
        assert!(circ < 1.0);
        assert!(circ > 0.5); // Square circularity is ~0.785
    }
}
