//! Tracking state structures

use serde::{Deserialize, Serialize};

/// Position of a tracked object at a specific frame
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackPosition {
    /// Frame number
    pub frame: usize,
    /// X coordinate (pixels)
    pub x: f32,
    /// Y coordinate (pixels)
    pub y: f32,
    /// Area at this position (pixels^2)
    pub area: f32,
}

/// A tracked object (floc) across multiple frames
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackedObject {
    /// Unique identifier
    pub id: u32,
    /// List of positions across frames
    pub positions: Vec<TrackPosition>,
    /// Frame where tracking started
    pub start_frame: usize,
    /// Last frame where object was seen
    pub last_frame: usize,
    /// Number of consecutive frames skipped
    pub skip_count: usize,
    /// Whether the track has been terminated
    pub terminated: bool,
}

impl TrackedObject {
    /// Create a new tracked object
    pub fn new(id: u32, start_frame: usize) -> Self {
        Self {
            id,
            positions: Vec::new(),
            start_frame,
            last_frame: start_frame,
            skip_count: 0,
            terminated: false,
        }
    }

    /// Add a new position to the track
    pub fn add_position(&mut self, frame: usize, x: f32, y: f32, area: f32) {
        self.positions.push(TrackPosition { frame, x, y, area });
        self.last_frame = frame;
        self.skip_count = 0;
    }

    /// Get the displacement vector between first and last positions
    pub fn displacement(&self) -> Option<(f32, f32)> {
        if self.positions.len() < 2 {
            return None;
        }

        let first = &self.positions[0];
        let last = self.positions.last()?;

        Some((last.x - first.x, last.y - first.y))
    }

    /// Calculate the total path length
    pub fn path_length(&self) -> f32 {
        if self.positions.len() < 2 {
            return 0.0;
        }

        let mut length = 0.0f32;
        for i in 1..self.positions.len() {
            let dx = self.positions[i].x - self.positions[i - 1].x;
            let dy = self.positions[i].y - self.positions[i - 1].y;
            length += (dx * dx + dy * dy).sqrt();
        }

        length
    }

    /// Calculate average velocity (pixels per frame)
    pub fn average_velocity(&self) -> Option<(f32, f32)> {
        let (dx, dy) = self.displacement()?;
        let frames = (self.last_frame - self.start_frame) as f32;

        if frames < 1.0 {
            return None;
        }

        Some((dx / frames, dy / frames))
    }

    /// Get the average size (area) of the object
    pub fn average_area(&self) -> f32 {
        if self.positions.is_empty() {
            return 0.0;
        }

        let sum: f32 = self.positions.iter().map(|p| p.area).sum();
        sum / self.positions.len() as f32
    }

    /// Get the track duration in frames
    pub fn duration(&self) -> usize {
        if self.positions.is_empty() {
            return 0;
        }
        self.last_frame - self.start_frame + 1
    }
}

/// Current tracking state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackingState {
    /// Not tracking
    Idle,
    /// Detecting objects in current frame
    Detecting,
    /// Actively tracking objects
    Tracking,
    /// Tracking paused
    Paused,
}

impl Default for TrackingState {
    fn default() -> Self {
        Self::Idle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tracked_object_displacement() {
        let track = TrackedObject {
            id: 1,
            positions: vec![
                TrackPosition { frame: 0, x: 0.0, y: 0.0, area: 100.0 },
                TrackPosition { frame: 1, x: 10.0, y: 20.0, area: 100.0 },
            ],
            start_frame: 0,
            last_frame: 1,
            skip_count: 0,
            terminated: false,
        };

        let (dx, dy) = track.displacement().unwrap();
        assert_eq!(dx, 10.0);
        assert_eq!(dy, 20.0);
    }

    #[test]
    fn test_tracked_object_path_length() {
        let track = TrackedObject {
            id: 1,
            positions: vec![
                TrackPosition { frame: 0, x: 0.0, y: 0.0, area: 100.0 },
                TrackPosition { frame: 1, x: 3.0, y: 4.0, area: 100.0 }, // distance = 5
                TrackPosition { frame: 2, x: 3.0, y: 4.0, area: 100.0 }, // distance = 0
            ],
            start_frame: 0,
            last_frame: 2,
            skip_count: 0,
            terminated: false,
        };

        let length = track.path_length();
        assert!((length - 5.0).abs() < 0.01);
    }
}