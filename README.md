<div align="center">

<img src="assets/irid-intro.webp" alt="irid logo" width="380" />

**A cross-platform TUI tool for images, written in pure Rust.**

[![Language](https://img.shields.io/badge/language-Rust-dea584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-d4b254?style=flat-square)](LICENSE)

</div>

---

## Overview

`irid` is a cross-platform terminal user interface (TUI) tool for working with images, built in pure Rust with a clean, modular layout.

## Modules

- **`ascii`** (`src/ascii/mod.rs`) — Converts an image to grayscale ASCII art (`to_ascii`) using the density ramp `.:-=+*#%@`.
- **`color`** (`src/color/mod.rs`) — Applies color filters (`apply`, `pb`, `tint`) via `Filter::BlackWhite` and `Filter::Tint { r, g, b }`.
- **`info`** (`src/info/mod.rs`) — Reads image metadata (file name, size, format, EXIF-aware resolution) and camera EXIF tags (camera, lens, date taken, aperture, exposure, ISO, focal length) without decoding the full image.
- **`resize`** (`src/resize/mod.rs`) — Resizes images (`resize`, `resize_default`) using `ResizeQuality` presets (`Low`, `Medium`, `High`, `UltraHigh`) mapped to `image::imageops::FilterType`, with default terminal character aspect adjustment (`0.5`, max `100` columns).

## Dependencies

- [`image`](https://crates.io/crates/image) (`0.25`) — Image decoding, header inspection, resizing, and pixel manipulation.
- [`kamadak-exif`](https://crates.io/crates/kamadak-exif) (`0.6`, imported as `exif`) — Pure-Rust EXIF metadata parsing.

## Project Structure

```text
.
├── assets/
│   └── irid-intro.webp    # Animated project logo
├── src/
│   ├── ascii/
│   │   └── mod.rs         # Image-to-ASCII conversion
│   ├── color/
│   │   └── mod.rs         # Color filters (B&W, RGB tint)
│   ├── info/
│   │   └── mod.rs         # Image metadata and EXIF reader
│   └── resize/
│       └── mod.rs         # Image resizing with quality presets
├── .gitignore
├── Cargo.toml
├── LICENSE
└── README.md
```

## License

This project is licensed under the [MIT License](LICENSE).
