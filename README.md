# image-slim

A CLI tool to compress images to target file size.

## Install

Download prebuilt binaries from [Releases](https://github.com/leleroyn/image-slim/releases):

- **Linux**: `image-slim-linux`
- **Windows**: `image-slim-windows.exe`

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

## Output Format

The tool outputs JSON format for easy parsing by other programs:

```json
{
  "code": 200,
  "msg": "OK",
  "override": false,
  "skip": false,
  "src_path": "/path/to/source.jpg",
  "target_path": "/path/to/source_slim.jpg",
  "ratio": 30,
  "src_size": 227,
  "target_size": 69,
  "cost_time": 150
}
```

### JSON Fields

| Field | Type | Description |
|------|------|-------------|
| `code` | number | 200 = success, 500 = error |
| `msg` | string | Status message |
| `override` | boolean | Whether original file was overridden |
| `skip` | boolean | true = skipped (dry-run or source smaller) |
| `src_path` | string | Source file path (absolute) |
| `target_path` | string | Output file path (empty if skip=true) |
| `ratio` | number? | Compression ratio % (null if skip) |
| `src_size` | number? | Source file size in KB (null if error) |
| `target_size` | number? | Target file size in KB (null if skip/error) |
| `cost_time` | number | Processing time in milliseconds |

### Status Codes

- **200**: Success (compressed or skipped)
- **500**: Error (file not found, unsupported format, etc.)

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