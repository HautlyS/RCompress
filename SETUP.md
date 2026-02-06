# Media Compressor - Setup Guide

## Quick Start

This project is a Tauri desktop application that combines React (frontend) with Rust (backend) for high-performance media compression.

## Prerequisites

- **Node.js 18+** - Download from https://nodejs.org/
- **Rust 1.70+** - Install from https://rustup.rs/
- **Git** - For version control

### Platform-Specific Requirements

#### Windows
- Visual Studio 2015 or later with C++ development tools
- Or: Windows 11 SDK

#### macOS
- Xcode Command Line Tools: `xcode-select --install`

#### Linux
- Build essentials: `sudo apt-get install build-essential libssl-dev`
- For Ubuntu: Additional libraries may be needed

## Installation Steps

### 1. Install Dependencies

```bash
npm install
```

This installs both JavaScript dependencies and the Tauri CLI.

### 2. Verify Rust Installation

```bash
rustc --version
cargo --version
```

### 3. Development Mode

To run the application in development with hot reload:

```bash
npm run tauri-dev
```

This starts:
- Vite dev server on http://localhost:5173
- Tauri window with live reload

### 4. Building for Production

To create a native application for your platform:

```bash
npm run tauri-build
```

Built applications will be in `src-tauri/target/release/bundle/`

#### Platform-Specific Builds

**For macOS:**
- Creates `.app` and `.dmg` installer

**For Windows:**
- Creates `.msi` installer and standalone `.exe`

**For Linux:**
- Creates `.deb` and `.AppImage` packages

## Project Structure

```
project/
├── src/                        # React Frontend
│   ├── components/
│   │   ├── CompressorInterface.tsx    # Main UI
│   │   ├── FileListView.tsx           # File list display
│   │   ├── SettingsPanel.tsx          # Settings configuration
│   │   └── ResultsView.tsx            # Results display
│   ├── App.tsx
│   └── index.css
│
├── src-tauri/                  # Rust Backend
│   ├── src/
│   │   ├── main.rs                    # Tauri commands entry point
│   │   ├── file_handler.rs            # Directory scanning
│   │   ├── compression.rs             # Compression logic
│   │   ├── models.rs                  # Data structures
│   │   └── config.rs                  # Configuration management
│   ├── Cargo.toml
│   └── tauri.conf.json
│
├── dist/                       # Built React app (generated)
├── package.json
├── vite.config.ts
└── README.md
```

## Tauri Commands (Frontend ↔ Backend)

The application communicates between React and Rust via these commands:

### `select_folder()`
Opens a native folder picker dialog.

**Response:** Folder path as string

### `scan_files(folder: String)`
Scans a folder for supported media files.

**Response:** Array of MediaFile objects with:
- `path`: Full file path
- `filename`: Just the filename
- `file_type`: Image or Video
- `size_bytes`: File size
- `dimensions`: (width, height) for images

### `compress_files(files: [], settings: {})`
Compresses a batch of files.

**Response:** Array of CompressionResult objects with:
- `success`: Boolean
- `original_size`: Bytes
- `compressed_size`: Bytes
- `compression_ratio`: Percentage saved
- `error_message`: If failed
- `processing_time_ms`: Time taken

### `get_file_info(path: String)`
Gets metadata about a single file.

**Response:** FileInfo object

## Configuration

Configuration is stored in platform-specific locations:

- **Windows**: `%APPDATA%\MediaCompressor\config.json`
- **macOS**: `~/Library/Application Support/MediaCompressor/config.json`
- **Linux**: `~/.config/media-compressor/config.json`

The config includes:
- Compression presets
- Default output folder
- Number of processing threads
- Backup settings

## Troubleshooting

### "Rust not found"
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### "Tauri CLI not found"
```bash
npm install -g @tauri-apps/cli
```

### Build fails on Linux
```bash
sudo apt-get install libssl-dev libgtk-3-dev libappindicator3-dev libwebkit2gtk-4.0-dev
```

### Development window won't open
- Check that no other instance is running on port 5173
- Try: `npm run tauri-dev` with `--verbose` flag

## Building & Distribution

### Creating an Installer

After running `npm run tauri-build`:

**Windows:**
- MSI installer at: `src-tauri/target/release/bundle/msi/`
- Standalone EXE at: `src-tauri/target/release/`

**macOS:**
- DMG installer at: `src-tauri/target/release/bundle/dmg/`

**Linux:**
- DEB package at: `src-tauri/target/release/bundle/deb/`
- AppImage at: `src-tauri/target/release/bundle/appimage/`

### Signing & Notarization

For macOS App Store and Windows deployment, additional signing steps are required. See Tauri documentation.

## Development Workflow

### 1. Make Frontend Changes
Edit files in `src/components/` - they'll hot reload

### 2. Make Backend Changes
Edit files in `src-tauri/src/` - restart Tauri window

### 3. Add Tauri Commands
- Define Rust function in `src-tauri/src/`
- Add `#[tauri::command]` attribute
- Register in `src/tauri-dev`

### 4. Run Type Checking
```bash
npm run typecheck
```

### 5. Lint Code
```bash
npm run lint
```

## Performance Optimization

The application uses several optimizations:

- **Parallel Processing**: Uses Rayon for multi-threaded compression
- **Lazy Loading**: Images loaded only when needed
- **Memory Efficiency**: Streams processing to avoid loading entire files
- **Optimized Bundling**: Terser for JavaScript, LTO for Rust

## Testing Compression

### Manual Testing

1. Create a test folder with sample images
2. Open Media Compressor
3. Select the test folder
4. Click "Scan Folder"
5. Choose a preset and click "Start Compression"
6. Compare original vs compressed sizes

### Automated Testing

Currently using manual testing. Future improvements:
- Unit tests for compression functions
- Integration tests with sample files
- CI/CD testing on all platforms

## Debugging

### Enable Debug Logging
Edit `src-tauri/src/main.rs` and modify logging level.

### Inspect Tauri Console
- Development mode: Check browser console (F12)
- Desktop app: Check system debug output

### Rust Backtrace
```bash
RUST_BACKTRACE=1 npm run tauri-dev
```

## Next Steps

1. **Install and run**: `npm install && npm run tauri-dev`
2. **Try compression**: Select a folder with images and compress
3. **Build release**: `npm run tauri-build`
4. **Deploy**: Distribute the installer from the bundle folder

## Resources

- **Tauri Documentation**: https://tauri.app/
- **Rust Book**: https://doc.rust-lang.org/book/
- **React Documentation**: https://react.dev/
- **Vite Documentation**: https://vitejs.dev/

## Support

For issues:
1. Check README.md for feature documentation
2. Review error messages in the development console
3. Check platform-specific troubleshooting above
4. Enable debug logging for more details
