//! Particle tracking implementation
//!
//! Uses a simple nearest-neighbor tracking approach with
//! configurable search radius and matching criteria.

use super::state::{TrackedObject, TrackPosition};
use crate::analysis::FlocProperties;
use serde::{Deserialize, Serialize};

/// Tracking configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackingConfig {
    /// Maximum search radius for matching (pixels)
    pub max_search_radius: f32,
    
    /// Maximum allowed size change ratio
    pub max_size_change: f32,
    
    /// Minimum track length to keep
    pub min_track_length: usize,
    
    /// Maximum frames to skip before terminating track
    pub max_skip_frames: usize,
    
    /// Weight for position in matching cost
    pub position_weight: f32,
    
    /// Weight for size in matching cost
    pub size_weight: f32,
}

impl Default for TrackingConfig {
    fn default() -> Self {
        Self {
            max_search_radius: 50.0,
            max_size_change: 0.5,
            min_track_length: 3,
            max_skip_frames: 2,
            position_weight: 1.0,
            size_weight: 0.5,
        }
    }
}

/// Particle tracker
pub struct Tracker {
    /// Configuration
    config: TrackingConfig,
    
    /// Active tracks
    tracks: Vec<TrackedObject>,
    
    /// Next track ID
    next_id: u32,
    
    /// Current frame number
    current_frame: usize,
}

impl Tracker {
    /// Create a new tracker with default configuration
    pub fn new() -> Self {
        Self::with_config(TrackingConfig::default())
    }

    /// Create a new tracker with custom configuration
    pub fn with_config(config: TrackingConfig) -> Self {
        Self {
            config,
            tracks: Vec::new(),
            next_id: 1,
            current_frame: 0,
        }
    }

    /// Update tracker with new detections
    pub fn update<'a>(&mut self, frame: usize, detections: &'a [FlocProperties]) -> Vec<(u32, &'a FlocProperties)> {
        self.current_frame = frame;
        let mut matched = Vec::new();
        let mut used_detections = vec![false; detections.len()];
        let mut used_tracks = vec![false; self.tracks.len()];

        // Build cost matrix
        let mut costs: Vec<(usize, usize, f32)> = Vec::new();
        
        for (t_idx, track) in self.tracks.iter().enumerate() {
            if let Some(last_pos) = track.positions.last() {
                for (d_idx, detection) in detections.iter().enumerate() {
                    let cost = self.matching_cost(last_pos, detection);
                    if cost < f32::MAX {
                        costs.push((t_idx, d_idx, cost));
                    }
                }
            }
        }

        // Sort by cost
        costs.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());

        // Greedy matching
        for (t_idx, d_idx, _cost) in costs {
            if used_tracks[t_idx] || used_detections[d_idx] {
                continue;
            }

            used_tracks[t_idx] = true;
            used_detections[d_idx] = true;

            // Update track
            let detection = &detections[d_idx];
            self.tracks[t_idx].positions.push(TrackPosition {
                frame,
                x: detection.centroid.0,
                y: detection.centroid.1,
                area: detection.area as f32,
            });
            self.tracks[t_idx].last_frame = frame;
            self.tracks[t_idx].skip_count = 0;

            matched.push((self.tracks[t_idx].id, detection));
        }

        // Handle unmatched tracks (skip or terminate)
        for (t_idx, track) in self.tracks.iter_mut().enumerate() {
            if !used_tracks[t_idx] {
                track.skip_count += 1;
            }
        }

        // Remove terminated tracks
        self.tracks.retain(|t| t.skip_count <= self.config.max_skip_frames);

        // Create new tracks for unmatched detections
        for (d_idx, detection) in detections.iter().enumerate() {
            if !used_detections[d_idx] {
                // New detections are not automatically started as tracks
                // They need to be explicitly added via add_detection
            }
        }

        matched
    }

    /// Add a detection as a new track
    pub fn add_detection(&mut self, frame: usize, detection: &FlocProperties) -> u32 {
        let id = self.next_id;
        self.next_id += 1;

        let track = TrackedObject {
            id,
            positions: vec![TrackPosition {
                frame,
                x: detection.centroid.0,
                y: detection.centroid.1,
                area: detection.area as f32,
            }],
            start_frame: frame,
            last_frame: frame,
            skip_count: 0,
            terminated: false,
        };

        self.tracks.push(track);
        id
    }

    /// Calculate matching cost between a track position and detection
    fn matching_cost(&self, pos: &TrackPosition, detection: &FlocProperties) -> f32 {
        let dx = pos.x - detection.centroid.0;
        let dy = pos.y - detection.centroid.1;
        let distance = (dx * dx + dy * dy).sqrt();

        if distance > self.config.max_search_radius {
            return f32::MAX;
        }

        let size_ratio = if pos.area > 0.0 && detection.area > 0 {
            let ratio = detection.area as f32 / pos.area;
            if ratio > 1.0 { ratio } else { 1.0 / ratio }
        } else {
            1.0
        };

        if size_ratio > 1.0 + self.config.max_size_change {
            return f32::MAX;
        }

        // Combined cost
        self.config.position_weight * distance
            + self.config.size_weight * (size_ratio - 1.0) * 100.0
    }

    /// Get all tracks
    pub fn tracks(&self) -> &[TrackedObject] {
        &self.tracks
    }

    /// Get mutable reference to tracks
    pub fn tracks_mut(&mut self) -> &mut Vec<TrackedObject> {
        &mut self.tracks
    }

    /// Get a specific track by ID
    pub fn get_track(&self, id: u32) -> Option<&TrackedObject> {
        self.tracks.iter().find(|t| t.id == id)
    }

    /// Remove a track by ID
    pub fn remove_track(&mut self, id: u32) -> Option<TrackedObject> {
        if let Some(idx) = self.tracks.iter().position(|t| t.id == id) {
            Some(self.tracks.remove(idx))
        } else {
            None
        }
    }

    /// Clear all tracks
    pub fn clear(&mut self) {
        self.tracks.clear();
        self.next_id = 1;
    }

    /// Get completed tracks (for export)
    pub fn get_completed_tracks(&self) -> Vec<&TrackedObject> {
        self.tracks.iter()
            .filter(|t| t.positions.len() >= self.config.min_track_length)
            .collect()
    }

    /// Calculate settling velocity for a track
    pub fn calculate_settling_velocity(&self, track: &TrackedObject, fps: f32) -> Option<f32> {
        if track.positions.len() < 2 {
            return None;
        }

        let first = &track.positions[0];
        let last = track.positions.last()?;

        let dy = last.y - first.y;
        let frames = (last.frame - first.frame) as f32;

        if frames < 1.0 {
            return None;
        }

        // Pixels per frame -> pixels per second
        Some(dy / frames * fps)
    }
}

impl Default for Tracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_detection(x: f32, y: f32, area: u32) -> FlocProperties {
        FlocProperties {
            centroid: (x, y),
            area,
            ..Default::default()
        }
    }

    #[test]
    fn test_add_detection() {
        let mut tracker = Tracker::new();
        
        let det = make_detection(100.0, 100.0, 500);
        let id = tracker.add_detection(0, &det);
        
        assert_eq!(id, 1);
        assert_eq!(tracker.tracks().len(), 1);
    }

    #[test]
    fn test_tracking_simple() {
        let mut tracker = Tracker::new();
        
        // Frame 0: Add detection
        let det0 = make_detection(100.0, 100.0, 500);
        tracker.add_detection(0, &det0);
        
        // Frame 1: Detection moves slightly
        let det1 = make_detection(105.0, 110.0, 510);
        let matched = tracker.update(1, &[det1]);
        
        assert_eq!(matched.len(), 1);
        assert_eq!(tracker.tracks()[0].positions.len(), 2);
    }
}
