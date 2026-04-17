# image-slim

A CLI tool to compress images to target file size.

## Install

Download prebuilt binaries from [Releases](https://github.com/leleroyn/image-slim/releases):

- **Linux**: `image-slim-linux-musl`
- **Windows**: `image-slim-windows-msvc.exe`

Or build from source:

```bash
cargo build --release
```

## Usage

```bash
# Compress image to target size (KB)
image-slim --src /path/to/image.jpg --compress-size 100

# Override original file
image-slim --src /path/to/image.jpg --compress-size 100 --override

# Dry run (show estimate without writing)
image-slim --src /path/to/image.jpg --compress-size 100 --dry-run
```

## Options

| Flag | Description |
|------|-------------|
| `-s, --src` | Source image file path (required) |
| `-c, --compress-size` | Target compress size in KB (required) |
| `-o, --override` | Override original file (default: adds `_slim` suffix) |
| `-d, --dry-run` | Show compression estimate without writing file |

## Examples

```bash
# Compress to 100KB, output to image_slim.jpg
image-slim --src photo.jpg --compress-size 100

# Compress and overwrite original
image-slim --src photo.jpg --compress-size 100 --override

# Check estimated result without writing
image-slim --src photo.jpg --compress-size 100 --dry-run
```

## Supported Formats

- JPEG (.jpg, .jpeg)
- PNG (.png)

If the source file is already smaller than the target size, no compression is performed.