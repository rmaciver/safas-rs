//! Video and image file handling
//!
//! Supports:
//! - Direct video files (AVI, MP4, MOV, MKV) via FFmpeg subprocess
//! - Image sequences (numbered image files)
//! - Single images
//!
//! FFmpeg must be installed and in PATH for video file support.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::fs;
use std::collections::{BTreeMap, HashMap};
use image::{RgbImage, GrayImage, DynamicImage, ImageBuffer, Luma};
use anyhow::{Result, Context, anyhow};

/// Maximum frames to keep in memory cache
const FRAME_CACHE_SIZE: usize = 50;

/// Video/Image file wrapper
pub struct VideoFile {
    /// Source type
    source: VideoSource,
    
    /// Video width
    width: u32,
    
    /// Video height  
    height: u32,
    
    /// Total number of frames
    frame_count: usize,
    
    /// Frames per second
    fps: f32,
    
    /// Current frame index
    current_frame: usize,
    
    /// Frame cache (frame_index -> image)
    frame_cache: HashMap<usize, RgbImage>,
    
    /// Cache order for LRU eviction
    cache_order: Vec<usize>,
}

/// Source type for video/images
enum VideoSource {
    /// Direct video file (use ffmpeg to extract frames)
    VideoFile {
        path: PathBuf,
    },
    /// Image sequence (numbered files in a directory)
    ImageSequence {
        frames: BTreeMap<usize, PathBuf>,
    },
    /// Single image
    SingleImage {
        image: DynamicImage,
    },
}

impl VideoFile {
    /// Open a video file, image sequence folder, or single image
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path_ref = path.as_ref();
        
        log::info!("Opening: {}", path_ref.display());
        
        if path_ref.is_dir() {
            Self::open_directory(path_ref)
        } else if path_ref.is_file() {
            Self::open_file(path_ref)
        } else {
            anyhow::bail!("Path does not exist: {}", path_ref.display())
        }
    }
    
    /// Open a single file (video or image)
    fn open_file(file: &Path) -> Result<Self> {
        let ext = file.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();
        
        // Check if it's a video file
        if matches!(ext.as_str(), "avi" | "mp4" | "mov" | "mkv" | "webm" | "wmv" | "flv") {
            return Self::open_video_file(file);
        }
        
        // Check if it's an image that might be part of a sequence
        if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "tiff" | "tif" | "bmp") {
            // Try to detect sequence
            if let Some(sequence) = Self::detect_sequence_from_file(file)? {
                if sequence.len() > 1 {
                    log::info!("Detected image sequence with {} frames", sequence.len());
                    return Self::open_sequence(sequence);
                }
            }
            
            // Single image
            let img = image::open(file)
                .with_context(|| format!("Failed to open image: {}", file.display()))?;
            
            let width = img.width();
            let height = img.height();
            
            return Ok(Self {
                source: VideoSource::SingleImage { image: img },
                width,
                height,
                frame_count: 1,
                fps: 1.0,
                current_frame: 0,
                frame_cache: HashMap::new(),
                cache_order: Vec::new(),
            });
        }
        
        anyhow::bail!("Unsupported file type: {}", ext)
    }
    
    /// Open a video file using ffmpeg
    fn open_video_file(file: &Path) -> Result<Self> {
        // Check if ffmpeg is available
        if !Self::ffmpeg_available() {
            anyhow::bail!("FFmpeg not found in PATH. Please install FFmpeg to open video files.");
        }
        
        // Get video info using ffprobe
        let (width, height, frame_count, fps) = Self::probe_video(file)?;
        
        log::info!("Video: {}x{}, {} frames, {:.2} fps", width, height, frame_count, fps);
        
        Ok(Self {
            source: VideoSource::VideoFile { path: file.to_path_buf() },
            width,
            height,
            frame_count,
            fps,
            current_frame: 0,
            frame_cache: HashMap::new(),
            cache_order: Vec::new(),
        })
    }
    
    /// Check if ffmpeg is available
    fn ffmpeg_available() -> bool {
        Command::new("ffmpeg")
            .arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
    
    /// Get video info using ffprobe
    fn probe_video(file: &Path) -> Result<(u32, u32, usize, f32)> {
        // Try ffprobe first
        let output = Command::new("ffprobe")
            .args([
                "-v", "error",
                "-select_streams", "v:0",
                "-count_packets",
                "-show_entries", "stream=width,height,r_frame_rate,nb_read_packets",
                "-of", "csv=p=0",
            ])
            .arg(file)
            .output()
            .with_context(|| "Failed to run ffprobe")?;
        
        if !output.status.success() {
            // Fallback: try to get info from ffmpeg
            return Self::probe_video_fallback(file);
        }
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        let parts: Vec<&str> = stdout.trim().split(',').collect();
        
        if parts.len() >= 3 {
            let width: u32 = parts[0].parse().unwrap_or(640);
            let height: u32 = parts[1].parse().unwrap_or(480);
            
            // Parse frame rate (might be "30/1" or "29.97")
            let fps: f32 = if parts[2].contains('/') {
                let fps_parts: Vec<&str> = parts[2].split('/').collect();
                let num: f32 = fps_parts[0].parse().unwrap_or(30.0);
                let den: f32 = fps_parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(1.0);
                num / den
            } else {
                parts[2].parse().unwrap_or(30.0)
            };
            
            // Frame count might be in parts[3]
            let frame_count: usize = parts.get(3)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            
            // If frame count is 0, estimate from duration
            let frame_count = if frame_count == 0 {
                Self::estimate_frame_count(file, fps)?
            } else {
                frame_count
            };
            
            return Ok((width, height, frame_count, fps));
        }
        
        Self::probe_video_fallback(file)
    }
    
    /// Fallback video probe using ffmpeg
    fn probe_video_fallback(file: &Path) -> Result<(u32, u32, usize, f32)> {
        let output = Command::new("ffmpeg")
            .args(["-i"])
            .arg(file)
            .args(["-f", "null", "-"])
            .output()?;
        
        let stderr = String::from_utf8_lossy(&output.stderr);
        
        // Parse dimensions from "Stream #0:0: Video: ..., 1920x1080, ..."
        let mut width = 640u32;
        let mut height = 480u32;
        let mut fps = 30.0f32;
        
        for line in stderr.lines() {
            if line.contains("Video:") {
                // Find dimensions like "1920x1080"
                for part in line.split(&[',', ' '][..]) {
                    if part.contains('x') && !part.contains(':') {
                        let dims: Vec<&str> = part.split('x').collect();
                        if dims.len() == 2 {
                            if let (Ok(w), Ok(h)) = (dims[0].parse(), dims[1].parse()) {
                                width = w;
                                height = h;
                            }
                        }
                    }
                    // Find fps like "30 fps" or "29.97 fps"
                    if part.ends_with("fps") || part.ends_with("tbr") {
                        if let Ok(f) = part.trim_end_matches(|c: char| !c.is_numeric() && c != '.').parse() {
                            fps = f;
                        }
                    }
                }
            }
        }
        
        let frame_count = Self::estimate_frame_count(file, fps)?;
        
        Ok((width, height, frame_count, fps))
    }
    
    /// Estimate frame count from duration
    fn estimate_frame_count(file: &Path, fps: f32) -> Result<usize> {
        let output = Command::new("ffprobe")
            .args([
                "-v", "error",
                "-show_entries", "format=duration",
                "-of", "csv=p=0",
            ])
            .arg(file)
            .output()?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        let duration: f32 = stdout.trim().parse().unwrap_or(0.0);
        
        let frame_count = (duration * fps).ceil() as usize;
        Ok(frame_count.max(1))
    }
    
    /// Extract a single frame from video using ffmpeg
    fn extract_frame(&mut self, frame_idx: usize) -> Result<RgbImage> {
        // Check cache first
        if let Some(img) = self.frame_cache.get(&frame_idx) {
            return Ok(img.clone());
        }
        
        let path = match &self.source {
            VideoSource::VideoFile { path } => path.clone(),
            _ => anyhow::bail!("Not a video file"),
        };
        
        // Calculate timestamp
        let timestamp = frame_idx as f64 / self.fps as f64;
        
        // Extract frame using ffmpeg
        let output = Command::new("ffmpeg")
            .args([
                "-ss", &format!("{:.6}", timestamp),
                "-i",
            ])
            .arg(&path)
            .args([
                "-vframes", "1",
                "-f", "image2pipe",
                "-vcodec", "png",
                "-",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .with_context(|| format!("Failed to extract frame {}", frame_idx))?;
        
        if output.stdout.is_empty() {
            anyhow::bail!("FFmpeg returned empty frame for index {}", frame_idx);
        }
        
        // Decode PNG from stdout
        let img = image::load_from_memory(&output.stdout)
            .with_context(|| "Failed to decode frame from ffmpeg")?;
        
        let rgb = img.to_rgb8();
        
        // Add to cache
        self.add_to_cache(frame_idx, rgb.clone());
        
        Ok(rgb)
    }
    
    /// Add frame to cache with LRU eviction
    fn add_to_cache(&mut self, frame_idx: usize, img: RgbImage) {
        // Remove from cache_order if already present
        self.cache_order.retain(|&x| x != frame_idx);
        
        // Evict oldest if cache is full
        while self.cache_order.len() >= FRAME_CACHE_SIZE {
            if let Some(oldest) = self.cache_order.first().copied() {
                self.cache_order.remove(0);
                self.frame_cache.remove(&oldest);
            }
        }
        
        // Add new frame
        self.frame_cache.insert(frame_idx, img);
        self.cache_order.push(frame_idx);
    }
    
    /// Open a directory as an image sequence
    fn open_directory(dir: &Path) -> Result<Self> {
        let frames = Self::find_image_sequence(dir)?;
        
        if frames.is_empty() {
            anyhow::bail!("No image files found in directory: {}", dir.display());
        }
        
        Self::open_sequence(frames)
    }
    
    /// Open an image sequence
    fn open_sequence(frames: BTreeMap<usize, PathBuf>) -> Result<Self> {
        let first_path = frames.values().next().unwrap();
        let first_img = image::open(first_path)
            .with_context(|| format!("Failed to open first frame: {}", first_path.display()))?;
        
        let width = first_img.width();
        let height = first_img.height();
        let frame_count = frames.len();
        
        log::info!("Loaded image sequence: {} frames, {}x{}", frame_count, width, height);
        
        Ok(Self {
            source: VideoSource::ImageSequence { frames },
            width,
            height,
            frame_count,
            fps: 30.0,
            current_frame: 0,
            frame_cache: HashMap::new(),
            cache_order: Vec::new(),
        })
    }
    
    /// Find all numbered image files in a directory
    fn find_image_sequence(dir: &Path) -> Result<BTreeMap<usize, PathBuf>> {
        let mut frames = BTreeMap::new();
        
        let entries = fs::read_dir(dir)
            .with_context(|| format!("Failed to read directory: {}", dir.display()))?;
        
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            
            let ext = path.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_lowercase())
                .unwrap_or_default();
            
            if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "tiff" | "tif" | "bmp") {
                continue;
            }
            
            if let Some(num) = Self::extract_frame_number(&path) {
                frames.insert(num, path);
            }
        }
        
        // If no numbered files, sort alphabetically
        if frames.is_empty() {
            let mut paths: Vec<PathBuf> = fs::read_dir(dir)?
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.is_file() && matches!(
                        p.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref(),
                        Some("png" | "jpg" | "jpeg" | "tiff" | "tif" | "bmp")
                    )
                })
                .collect();
            
            paths.sort();
            
            for (i, path) in paths.into_iter().enumerate() {
                frames.insert(i, path);
            }
        }
        
        Ok(frames)
    }
    
    /// Detect if a file is part of a numbered sequence
    fn detect_sequence_from_file(file: &Path) -> Result<Option<BTreeMap<usize, PathBuf>>> {
        let parent = file.parent().unwrap_or(Path::new("."));
        let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");
        
        let pattern = Self::extract_pattern(stem);
        if pattern.is_none() {
            return Ok(None);
        }
        
        let (prefix, _num, suffix) = pattern.unwrap();
        let mut frames = BTreeMap::new();
        
        for entry in fs::read_dir(parent)?.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            
            let entry_ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if entry_ext.to_lowercase() != ext.to_lowercase() {
                continue;
            }
            
            let entry_stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            
            if entry_stem.starts_with(&prefix) && entry_stem.ends_with(&suffix) {
                let num_part = &entry_stem[prefix.len()..entry_stem.len() - suffix.len()];
                if let Ok(num) = num_part.parse::<usize>() {
                    frames.insert(num, path);
                }
            }
        }
        
        Ok(Some(frames))
    }
    
    /// Extract the numeric pattern from a filename
    fn extract_pattern(stem: &str) -> Option<(String, usize, String)> {
        let chars: Vec<char> = stem.chars().collect();
        let mut end = chars.len();
        let mut start = end;
        
        for i in (0..chars.len()).rev() {
            if chars[i].is_ascii_digit() {
                end = i + 1;
                start = i;
                break;
            }
        }
        
        if start == end {
            return None;
        }
        
        for i in (0..start).rev() {
            if chars[i].is_ascii_digit() {
                start = i;
            } else {
                break;
            }
        }
        
        let prefix: String = chars[..start].iter().collect();
        let num_str: String = chars[start..end].iter().collect();
        let suffix: String = chars[end..].iter().collect();
        
        num_str.parse::<usize>().ok().map(|num| (prefix, num, suffix))
    }
    
    /// Extract frame number from filename
    fn extract_frame_number(path: &Path) -> Option<usize> {
        let stem = path.file_stem()?.to_str()?;
        
        let mut num_str = String::new();
        for c in stem.chars().rev() {
            if c.is_ascii_digit() {
                num_str.insert(0, c);
            } else if !num_str.is_empty() {
                break;
            }
        }
        
        if num_str.is_empty() {
            None
        } else {
            num_str.parse().ok()
        }
    }

    /// Get video width
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Get video height
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Get total frame count
    pub fn frame_count(&self) -> usize {
        self.frame_count
    }

    /// Get frames per second
    pub fn fps(&self) -> f32 {
        self.fps
    }
    
    /// Set frames per second
    pub fn set_fps(&mut self, fps: f32) {
        self.fps = fps;
    }

    /// Get current frame index
    pub fn current_frame(&self) -> usize {
        self.current_frame
    }

    /// Seek to a specific frame
    pub fn seek(&mut self, frame: usize) -> Result<()> {
        if frame >= self.frame_count {
            anyhow::bail!("Frame {} is out of range (max: {})", frame, self.frame_count - 1);
        }
        self.current_frame = frame;
        Ok(())
    }

    /// Read the current frame as RGB
    pub fn read_rgb(&mut self) -> Result<RgbImage> {
        match &self.source {
            VideoSource::SingleImage { image } => Ok(image.to_rgb8()),
            
            VideoSource::VideoFile { .. } => self.extract_frame(self.current_frame),
            
            VideoSource::ImageSequence { frames } => {
                // Check cache
                if let Some(img) = self.frame_cache.get(&self.current_frame) {
                    return Ok(img.clone());
                }
                
                let path = frames.values().nth(self.current_frame)
                    .ok_or_else(|| anyhow!("Frame {} not found", self.current_frame))?
                    .clone();
                
                let img = image::open(&path)
                    .with_context(|| format!("Failed to load frame: {}", path.display()))?;
                
                let rgb = img.to_rgb8();
                self.add_to_cache(self.current_frame, rgb.clone());
                Ok(rgb)
            }
        }
    }

    /// Read the current frame as grayscale
    pub fn read_gray(&mut self) -> Result<GrayImage> {
        let rgb = self.read_rgb()?;
        
        let gray = ImageBuffer::from_fn(rgb.width(), rgb.height(), |x, y| {
            let pixel = rgb.get_pixel(x, y);
            let gray_val = (0.299 * pixel[0] as f32 
                         + 0.587 * pixel[1] as f32 
                         + 0.114 * pixel[2] as f32) as u8;
            Luma([gray_val])
        });
        
        Ok(gray)
    }

    /// Read a specific frame as grayscale
    pub fn read_frame_gray(&mut self, frame: usize) -> Result<GrayImage> {
        self.seek(frame)?;
        self.read_gray()
    }
    
    /// Read a specific frame as RGB
    pub fn read_frame_rgb(&mut self, frame: usize) -> Result<RgbImage> {
        self.seek(frame)?;
        self.read_rgb()
    }

    /// Get the file path
    pub fn path(&self) -> Option<&Path> {
        match &self.source {
            VideoSource::VideoFile { path } => Some(path),
            _ => None,
        }
    }
    
    /// Check if this is a single image
    pub fn is_single_image(&self) -> bool {
        matches!(self.source, VideoSource::SingleImage { .. })
    }
    
    /// Check if this is an image sequence
    pub fn is_sequence(&self) -> bool {
        matches!(self.source, VideoSource::ImageSequence { .. })
    }
    
    /// Check if this is a video file
    pub fn is_video(&self) -> bool {
        matches!(self.source, VideoSource::VideoFile { .. })
    }
    
    /// Clear the frame cache
    pub fn clear_cache(&mut self) {
        self.frame_cache.clear();
        self.cache_order.clear();
    }
}

/// Load a single image file as grayscale
pub fn load_image_gray<P: AsRef<Path>>(path: P) -> Result<GrayImage> {
    let img = image::open(path.as_ref())
        .with_context(|| format!("Failed to open image: {}", path.as_ref().display()))?;
    Ok(img.to_luma8())
}

/// Load a single image file as RGB
pub fn load_image_rgb<P: AsRef<Path>>(path: P) -> Result<RgbImage> {
    let img = image::open(path.as_ref())
        .with_context(|| format!("Failed to open image: {}", path.as_ref().display()))?;
    Ok(img.to_rgb8())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ffmpeg_available() {
        // Just test that the function runs
        let _ = VideoFile::ffmpeg_available();
    }
    
    #[test]
    fn test_extract_frame_number() {
        assert_eq!(VideoFile::extract_frame_number(Path::new("frame_001.png")), Some(1));
        assert_eq!(VideoFile::extract_frame_number(Path::new("frame001.png")), Some(1));
        assert_eq!(VideoFile::extract_frame_number(Path::new("001.png")), Some(1));
        assert_eq!(VideoFile::extract_frame_number(Path::new("test.png")), None);
    }
}
