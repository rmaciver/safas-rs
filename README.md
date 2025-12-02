# SAFAS-RS

**Sedimentation and Floc Analysis Software — Rust Edition**

<p align="center">
  <img src="docs/safas_logo.png" alt="SAFAS Logo" width="450"/>
</p>


SAFAS-RS is a complete rewrite of [SAFAS](https://github.com/rmaciver/safas) in Rust, providing the same powerful floc analysis capabilities with improved performance and easier deployment.

## What is SAFAS?

SAFAS (Sedimentation and Floc Analysis Software) is a tool for processing and interpreting images and videos of flocs (aggregates / cohesive sediments). It enables direct analysis of floc videos to measure:

- **Size** — Equivalent diameter, area, perimeter
- **Morphology** — Circularity, solidity, aspect ratio, eccentricity
- **Settling velocity** — Tracked across multiple frames

Results can be exported to Excel (.xlsx) for further analysis or reporting.

## Why SAFAS-RS?

The original Python version of SAFAS provided a standalone .exe download for Windows users — no Python installation required. However, *creating* that .exe was complex for the developer, requiring conda environments, PyInstaller configuration, OpenCV packaging, and careful dependency management. The resulting package was large (200+ MB) and releasing updates was time-consuming.

SAFAS-RS simplifies development while maintaining the same easy user experience:

| Feature | Python Version | Rust Version |
|---------|---------------|--------------|
| **User experience** | ✅ Download .exe and run | ✅ Download .exe and run |
| **Package size** | ~200 MB | ~15 MB |
| **Developer build process** | Complex (conda + PyInstaller + OpenCV) | Simple (`cargo build --release`) |
| **Build time** | Minutes + manual packaging steps | ~2 minutes, single command |
| **Dev dependencies** | Python, conda, many packages | Just Rust toolchain |
| **Startup time** | Slower (Python interpreter bundled) | Instant (native code) |
| **Video support** | Direct via OpenCV | Via FFmpeg subprocess |
| **GPU acceleration** | OpenCV + OpenCL | Not yet (planned) |

### Key Benefits

**For users:**
- **Same easy experience** — Download, extract, run. No installation needed.
- **Smaller download** — ~15 MB vs 200+ MB
- **Faster startup** — Native code, no interpreter overhead

**For development:**
- **Simple builds** — Just `cargo build --release`. No PyInstaller headaches.
- **Easy releases** — Single binary, easy to distribute
- **Cross-platform** — Same build process on Windows, macOS, Linux
- **Modern tooling** — Cargo handles all dependencies automatically

## Installation

### Pre-built Binaries

Download the latest release for your platform from the [Releases](https://github.com/rmaciver/safas-rs/releases) page.

### Building from Source

**Requirements:** [Rust 1.70+](https://rustup.rs/)

```bash
git clone https://github.com/rmaciver/safas-rs
cd safas-rs
cargo build --release
```

The executable will be at `target/release/safas` (or `safas.exe` on Windows).

### FFmpeg (for video files)

To open video files directly (AVI, MP4, MOV, etc.), install FFmpeg:

- **Windows**: Download from [gyan.dev](https://www.gyan.dev/ffmpeg/builds/) and add to PATH
- **macOS**: `brew install ffmpeg`
- **Linux**: `sudo apt install ffmpeg`

Alternatively, convert videos to image sequences using any tool and open the folder directly.

## Usage

### Quick Start

1. Launch SAFAS-RS
2. **File → Open File** to load a video, or **File → Open Folder** for an image sequence
3. Go to the **🔬 Filter** tab and adjust parameters, then click **Apply Filters**
4. Switch to the **🎯 Track** tab:
   - Click detected objects (yellow circles) to select them
   - Press **A** to add selected objects to tracking
   - Press **N** to advance frame and track objects
5. Go to **💾 Save** tab and export results to Excel

### Keyboard Shortcuts

| Key | Action |
|-----|--------|
| **A** | Add selected objects to tracking |
| **N** | Next frame + track |
| **P** | Previous frame |
| **Home** | First frame |
| **End** | Last frame |
| **Esc** | Clear selection |
| **Scroll** | Zoom in/out |

### Supported Formats

**Video files** (requires FFmpeg):
- AVI, MP4, MOV, MKV, WebM

**Image sequences**:
- PNG, JPG, JPEG, TIFF, BMP
- Numbered files are automatically detected (e.g., `frame_001.png`, `img0001.jpg`)

### Filter Parameters

| Parameter | Description |
|-----------|-------------|
| **Blur kernel** | Gaussian blur size (reduces noise) |
| **CLAHE** | Contrast Limited Adaptive Histogram Equalization |
| **Threshold method** | Otsu (automatic), Adaptive, or Manual |
| **Invert** | For dark objects on light background |
| **Morphology** | Opening/closing to clean up binary image |
| **Size filters** | Min/max area and circularity |

## Output

Results are exported to Excel with the following columns:

| Column | Description |
|--------|-------------|
| `id` | Unique object identifier |
| `frame` | Frame number |
| `x`, `y` | Centroid position (pixels) |
| `area` | Area (pixels²) |
| `perimeter` | Perimeter (pixels) |
| `equivalent_diameter` | Diameter of circle with same area |
| `circularity` | 4π × area / perimeter² (1.0 = circle) |
| `solidity` | Area / convex hull area |
| `aspect_ratio` | Major axis / minor axis |
| `settling_velocity` | Vertical velocity (pixels/frame) |

## Development

### Project Structure

```
safas-rs/
├── src/
│   ├── main.rs              # Entry point
│   ├── gui/                  # GUI components (egui)
│   │   └── app.rs            # Main application logic
│   ├── image/                # Image processing
│   │   ├── filters.rs        # Filter pipeline
│   │   ├── segmentation.rs   # Connected components
│   │   └── contours.rs       # Contour detection
│   ├── tracking/             # Particle tracking
│   │   ├── tracker.rs        # Track matching
│   │   └── state.rs          # Track state
│   ├── analysis/             # Morphological analysis
│   │   └── properties.rs     # Floc properties
│   └── io/                   # Input/Output
│       ├── video.rs          # Video/image loading
│       ├── export.rs         # Excel export
│       └── config.rs         # Configuration
└── Cargo.toml
```

### Building

```bash
# Debug build (faster compile, slower runtime)
cargo build

# Release build (slower compile, optimized)
cargo build --release

# Run tests
cargo test

# Run with logging
RUST_LOG=debug cargo run
```

### Dependencies

- [egui](https://github.com/emilk/egui) — Immediate mode GUI
- [image](https://github.com/image-rs/image) — Image processing
- [imageproc](https://github.com/image-rs/imageproc) — Image processing algorithms
- [rust_xlsxwriter](https://github.com/jmcnamara/rust_xlsxwriter) — Excel export
- [native-dialog](https://github.com/balthild/native-dialog-rs) — File dialogs

## Roadmap

- [ ] GPU acceleration (wgpu)
- [ ] Batch processing mode
- [ ] Configuration file import/export
- [ ] Calibration (pixels to physical units)
- [ ] Advanced tracking algorithms
- [ ] Plugin system for custom filters

## Citation

If you use SAFAS in your research, please cite:

```bibtex
@software{safas,
  author = {MacIver, M. Ryan},
  title = {SAFAS: Sedimentation and Floc Analysis Software},
  url = {https://github.com/rmaciver/safas},
  year = {2019}
}
```

## License

MIT License — see [LICENSE](LICENSE) for details.

## Author

**M. Ryan MacIver**

- Original SAFAS (Python): [github.com/rmaciver/safas](https://github.com/rmaciver/safas)
- SAFAS-RS (Rust): [github.com/rmaciver/safas-rs](https://github.com/rmaciver/safas-rs)
- Documentation: [safas.readthedocs.io](https://safas.readthedocs.io)

## Acknowledgments

- The image processing algorithms are based on OpenCV and scikit-image approaches
- Built with the excellent [egui](https://github.com/emilk/egui) GUI library by Emil Ernerfeldt