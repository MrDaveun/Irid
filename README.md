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

- **`resize`** (`src/resize/mod.rs`) — Resizes images (`resize`, `resize_default`) using `ResizeQuality` presets (`Low`, `Medium`, `High`, `UltraHigh`) mapped to `image::imageops::FilterType`, with default terminal character aspect adjustment (`0.5`, max `100` columns).
- **`ascii`** (`src/ascii/mod.rs`) — Converts an image to grayscale ASCII art (`to_ascii`) using the density ramp `.:-=+*#%@`.

## Project Structure

```text
.
├── assets/
│   └── irid-intro.webp    # Animated project logo
├── src/
│   ├── ascii/
│   │   └── mod.rs         # Image-to-ASCII conversion
│   └── resize/
│       └── mod.rs         # Image resizing with quality presets
├── .gitignore
├── LICENSE
└── README.md
```

## License

This project is licensed under the [MIT License](LICENSE).
