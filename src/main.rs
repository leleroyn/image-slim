use clap::Parser;
use image::codecs::jpeg::JpegEncoder;
use image::{ImageFormat, ImageReader};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

#[derive(Parser, Debug)]
#[command(name = "image-slim")]
#[command(about = "A CLI tool to compress images to target size", long_about = None)]
struct Args {
    #[arg(short, long, help = "Source image file path")]
    src: PathBuf,

    #[arg(short, long, help = "Target compress size in KB")]
    compress_size: u32,

    #[arg(short, long = "override", help = "Override original file (without this, adds _slim suffix)")]
    override_file: bool,

    #[arg(short, long, help = "Dry run mode - show compression estimate without writing file")]
    dry_run: bool,
}

fn get_file_size_kb(path: &Path) -> u32 {
    let metadata = fs::metadata(path).expect("Failed to read file metadata");
    (metadata.len() / 1024) as u32
}

fn get_image_format(path: &Path) -> Option<ImageFormat> {
    let ext = path.extension()?.to_str()?.to_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" => Some(ImageFormat::Jpeg),
        "png" => Some(ImageFormat::Png),
        _ => None,
    }
}

fn compress_jpeg(image: &image::DynamicImage, quality: u8) -> Vec<u8> {
    let mut buffer = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut buffer, quality);
    encoder.encode_image(image).unwrap();
    buffer
}

fn compress_png(image: &image::DynamicImage) -> Vec<u8> {
    let mut buffer = Vec::new();
    let mut cursor = Cursor::new(&mut buffer);
    image.write_to(&mut cursor, ImageFormat::Png).unwrap();
    buffer
}

fn binary_search_compress(
    image: &image::DynamicImage,
    target_size_kb: u32,
    format: ImageFormat,
) -> (Vec<u8>, u8) {
    let mut low = 10u8;
    let mut high = 100u8;
    let mut best_result: Option<(Vec<u8>, u8)> = None;

    while low <= high {
        let mid = (low + high) / 2;
        let compressed = match format {
            ImageFormat::Jpeg => compress_jpeg(image, mid),
            ImageFormat::Png => compress_png(image),
            _ => compress_jpeg(image, mid),
        };
        let size_kb = (compressed.len() / 1024) as u32;

        if size_kb <= target_size_kb {
            best_result = Some((compressed, mid));
            high = mid - 1;
        } else {
            low = mid + 1;
        }
    }

    best_result.unwrap_or_else(|| {
        let compressed = compress_jpeg(image, 10);
        (compressed, 10)
    })
}

fn main() {
    let args = Args::parse();

    if !args.src.exists() {
        eprintln!("Error: Source file '{}' does not exist", args.src.display());
        std::process::exit(1);
    }

    if args.compress_size == 0 {
        eprintln!("Error: compress-size must be a positive integer");
        std::process::exit(1);
    }

    let source_size = get_file_size_kb(&args.src);

    if source_size <= args.compress_size {
        println!(
            "Source file size ({} KB) is already smaller than target ({} KB). No compression needed.",
            source_size, args.compress_size
        );
        return;
    }

    let format = match get_image_format(&args.src) {
        Some(f) => f,
        None => {
            eprintln!("Error: Unsupported image format. Only JPEG and PNG are supported.");
            std::process::exit(1);
        }
    };

    let img = match ImageReader::open(&args.src) {
        Ok(reader) => reader.decode().expect("Failed to decode image"),
        Err(e) => {
            eprintln!("Error: Failed to read image: {}", e);
            std::process::exit(1);
        }
    };

    let target_size_kb = args.compress_size;

    if args.dry_run {
        let (compressed, quality) = binary_search_compress(&img, target_size_kb, format);
        let compressed_size_kb = (compressed.len() / 1024) as u32;
        let ratio = (compressed_size_kb as f64 / source_size as f64 * 100.0) as u32;

        println!("=== Dry Run Results ===");
        println!("Source: {} KB", source_size);
        println!("Target: {} KB", target_size_kb);
        println!("Estimated compressed size: {} KB", compressed_size_kb);
        println!("Estimated compression ratio: {}%", ratio);
        println!("Estimated quality: {}", quality);
        println!("=======================");
    } else {
        let (compressed, quality) = binary_search_compress(&img, target_size_kb, format);
        let compressed_size_kb = (compressed.len() / 1024) as u32;

        let output_path = if args.override_file {
            args.src.clone()
        } else {
            let parent = args.src.parent().unwrap_or(Path::new("."));
            let stem = args.src.file_stem().unwrap_or_default().to_str().unwrap_or("image");
            let ext = args.src.extension().unwrap_or_default().to_str().unwrap_or("jpg");
            parent.join(format!("{}_slim.{}", stem, ext))
        };

        fs::write(&output_path, &compressed).expect("Failed to write compressed file");

        let ratio = (compressed_size_kb as f64 / source_size as f64 * 100.0) as u32;
        println!(
            "Compressed: {} KB -> {} KB ({}% of original) at quality {}",
            source_size, compressed_size_kb, ratio, quality
        );
        println!("Output: {}", output_path.display());
    }
}