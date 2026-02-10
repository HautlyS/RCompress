# 🚀 RCompress - Quick Reference Guide

## Installation

```bash
# Build all binaries
cargo build --release

# Binaries will be in:
# - target/release/rcompress-cli
# - target/release/rcompress-tui
# - target/release/rcompress-gui (Tauri app)
```

## CLI Usage

### Basic Compression
```bash
# Compress a single file
rcompress-cli compress path/to/image.jpg

# Compress a directory
rcompress-cli compress-dir path/to/folder

# With custom settings
rcompress-cli compress image.jpg --quality 85 --format webp

# Show available presets
rcompress-cli presets
```

### CLI Options
- `--quality <1-100>` - Compression quality (default: 80)
- `--format <webp|avif|jpeg|png>` - Output format (default: webp)
- `--output <path>` - Output folder (default: same as input)
- `--parallel` - Use parallel compression
- `--backup` - Create backup before overwrite
- `--max-width <pixels>` - Maximum width
- `--max-height <pixels>` - Maximum height

## TUI Usage

### Launch
```bash
rcompress-tui
```

### Keyboard Shortcuts

#### Main Screen
- `i` - Edit input path
- `Enter` - Scan directory
- `p` - Cycle through presets
- `s` - Open settings
- `c` - Start compression
- `q` - Quit

#### Editing Mode
- `ESC` - Cancel editing
- `Enter` - Confirm path
- `Backspace` - Delete character
- Type to edit path

#### Settings Screen
- `↑/↓` - Adjust quality
- `←/→` - Change format
- `ESC` - Return to main

### Visual Guide
```
┌─────────────────────────────────────────┐
│  🗜️  RCompress TUI - Media Compression  │
├─────────────────────────────────────────┤
│ 📁 Input                                │
│ Path: /home/user/images                 │
│ 💡 Press 'i' to edit path, Enter to scan│
├─────────────────────────────────────────┤
│ 📦 Files (5 found)                      │
│ 🖼️ 1. photo1.jpg (2.5 MB)              │
│ 🖼️ 2. photo2.png (1.8 MB)              │
│ 🎬 3. video.mp4 (15.2 MB)               │
├─────────────────────────────────────────┤
│ ⚙️  Current Settings                    │
│ 🎯 Preset: Balanced                     │
│ ⚙️  Quality: 80%                        │
│ 📄 Format: webp                         │
│ ⌨️  p cycle | s settings | c compress   │
└─────────────────────────────────────────┘
```

## GUI Usage

### Launch
```bash
# Development mode
pnpm tauri dev

# Production build
pnpm tauri build
```

### Features
1. **Folder Selection**
   - Click "📂 Browse Folder" button
   - Or drag & drop files/folders

2. **Settings Configuration**
   - Quality slider (1-100%)
   - Format dropdown (WebP, AVIF, JPEG, PNG)
   - Advanced options (backup, parallel, etc.)

3. **Compression**
   - Click "🗜️ Compress Files" button
   - Watch real-time progress
   - View statistics after completion

4. **Presets**
   - Quick presets for common scenarios
   - Web Fast, Balanced, Maximum Quality, etc.

## Presets

### Available Presets

1. **Minimum Size** (Quality: 60, Format: WebP)
   - Smallest file size
   - Good for web thumbnails

2. **Maximum Quality** (Quality: 95, Format: AVIF)
   - Best quality
   - Larger file size

3. **Balanced** (Quality: 80, Format: WebP)
   - Good balance of size and quality
   - Recommended for most use cases

4. **Web Fast** (Quality: 75, Format: WebP, Max: 1920x1080)
   - Optimized for web
   - Fast loading times

## File Support

### Image Formats
- ✅ JPEG/JPG
- ✅ PNG
- ✅ WebP
- ✅ AVIF
- ✅ BMP
- ✅ TIFF
- ✅ GIF

### Video Formats
- ✅ MP4
- ✅ AVI
- ✅ MKV
- ✅ MOV
- ✅ WebM

## Advanced Features

### Buffered I/O
- Automatically enabled for files >10MB
- 8KB buffer size
- Improves performance for large files

### File Locking
- Prevents corruption during parallel writes
- Automatic exclusive locks
- Safe concurrent compression

### Backup Creation
- Enable with `--backup` flag or in settings
- Creates `.backup` file before overwrite
- Preserves original content

### Path Validation
- Automatic validation of input paths
- Checks for existence, permissions, type
- Clear error messages

### Adaptive Compression
- Analyzes image content
- Adjusts quality based on complexity
- Better results for different image types

## Performance Tips

1. **Use Parallel Mode**
   - Faster for multiple files
   - Utilizes all CPU cores
   - Enable with `--parallel` or in settings

2. **Choose Right Format**
   - WebP: Best balance (recommended)
   - AVIF: Best compression (slower)
   - JPEG: Universal compatibility
   - PNG: Lossless (larger files)

3. **Optimize Quality**
   - 80-85: Good for most images
   - 60-75: Web thumbnails
   - 90-95: High-quality prints

4. **Resize Large Images**
   - Set max dimensions
   - Reduces file size significantly
   - Maintains aspect ratio

## Troubleshooting

### Common Issues

**"No space left on device"**
- Free up disk space
- Check output folder permissions

**"Permission denied"**
- Check file/folder permissions
- Run with appropriate user rights

**"Corrupted image"**
- File may be damaged
- Try different format
- Check original file

**"FFmpeg not found" (video compression)**
- Install FFmpeg: `sudo apt install ffmpeg`
- Or download from ffmpeg.org

### Getting Help

1. Check error messages (they're descriptive!)
2. Review this guide
3. Check GitHub issues
4. Run with `--verbose` flag for details

## Examples

### Batch Compress with Backup
```bash
rcompress-cli compress-dir ~/Photos \
  --quality 85 \
  --format webp \
  --backup \
  --parallel
```

### Resize for Web
```bash
rcompress-cli compress-dir ~/Images \
  --quality 75 \
  --format webp \
  --max-width 1920 \
  --max-height 1080
```

### High Quality Archive
```bash
rcompress-cli compress-dir ~/Archive \
  --quality 95 \
  --format avif \
  --backup
```

### Quick Web Thumbnails
```bash
rcompress-cli compress-dir ~/Thumbnails \
  --quality 60 \
  --format webp \
  --max-width 400 \
  --max-height 400 \
  --parallel
```

## Statistics

After compression, you'll see:
- **Total Files**: Number of files processed
- **Success Rate**: Percentage of successful compressions
- **Total Saved**: Total space saved
- **Average Ratio**: Average compression ratio
- **Processing Time**: Total time taken

## Tips & Tricks

1. **Test First**: Try on a few files before batch processing
2. **Keep Originals**: Use backup option for important files
3. **Use Presets**: Start with presets, then customize
4. **Monitor Progress**: TUI/GUI show real-time progress
5. **Parallel Mode**: Much faster for large batches
6. **Format Choice**: WebP is usually the best choice

## Keyboard Shortcuts Summary

### TUI
| Key | Action |
|-----|--------|
| `i` | Edit path |
| `Enter` | Scan/Confirm |
| `p` | Cycle presets |
| `s` | Settings |
| `c` | Compress |
| `q` | Quit |
| `ESC` | Cancel/Back |
| `↑↓` | Adjust quality |
| `←→` | Change format |

### GUI
- Standard mouse/touch interface
- Drag & drop support
- Keyboard navigation in forms

---

**Need more help?** Check the full documentation in the repository!
