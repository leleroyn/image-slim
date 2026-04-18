use clap::Parser;
use image::codecs::jpeg::JpegEncoder;
use image::{ImageFormat, ImageReader};
use serde::Serialize;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn normalize_path(path: &Path) -> String {
    path.to_path_buf()
        .as_path()
        .display()
        .to_string()
        .replace('\\', "/")
}

#[derive(Parser, Debug)]
#[command(name = "image-slim")]
#[command(about = "A CLI tool to compress images to target size", long_about = None)]
struct Args {
    #[arg(short, long, help = "Source image file path")]
    src: PathBuf,

    #[arg(short, long, help = "Target compress size in KB")]
    compress_size: u32,

    #[arg(
        short,
        long = "override",
        help = "Override original file (without this, adds _slim suffix)"
    )]
    override_file: bool,

    #[arg(
        short,
        long,
        help = "Dry run mode - show compression estimate without writing file"
    )]
    dry_run: bool,
}

#[derive(Serialize)]
struct JsonResult {
    code: u32,
    msg: String,
    #[serde(rename = "override")]
    override_flag: bool,
    skip: bool,
    #[serde(rename = "src_path")]
    src_path: String,
    #[serde(rename = "target_path")]
    target_path: String,
    ratio: Option<u32>,
    #[serde(rename = "src_size")]
    src_size: Option<u32>,
    #[serde(rename = "target_size")]
    target_size: Option<u32>,
    #[serde(rename = "cost_time")]
    cost_time: u64,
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

fn output_json(result: JsonResult) {
    println!("{}", serde_json::to_string(&result).unwrap());
}

fn main() {
    let start_time = Instant::now();
    let args = Args::parse();

    if !args.src.exists() {
        let result = JsonResult {
            code: 500,
            msg: "source file not found".to_string(),
            override_flag: args.override_file,
            skip: true,
            src_path: normalize_path(&args.src),
            target_path: String::new(),
            ratio: None,
            src_size: None,
            target_size: None,
            cost_time: start_time.elapsed().as_millis() as u64,
        };
        output_json(result);
        return;
    }

    if args.compress_size == 0 {
        let result = JsonResult {
            code: 500,
            msg: "compress-size must be positive".to_string(),
            override_flag: args.override_file,
            skip: true,
            src_path: normalize_path(&args.src),
            target_path: String::new(),
            ratio: None,
            src_size: None,
            target_size: None,
            cost_time: start_time.elapsed().as_millis() as u64,
        };
        output_json(result);
        return;
    }

    let source_size = get_file_size_kb(&args.src);

    if source_size <= args.compress_size {
        let result = JsonResult {
            code: 200,
            msg: "source already smaller than target".to_string(),
            override_flag: args.override_file,
            skip: true,
            src_path: normalize_path(&args.src),
            target_path: String::new(),
            ratio: None,
            src_size: Some(source_size),
            target_size: None,
            cost_time: start_time.elapsed().as_millis() as u64,
        };
        output_json(result);
        return;
    }

    let format = match get_image_format(&args.src) {
        Some(f) => f,
        None => {
            let result = JsonResult {
                code: 500,
                msg: "unsupported image format".to_string(),
                override_flag: args.override_file,
                skip: true,
                src_path: args.src.display().to_string(),
                target_path: String::new(),
                ratio: None,
                src_size: Some(source_size),
                target_size: None,
                cost_time: start_time.elapsed().as_millis() as u64,
            };
            output_json(result);
            return;
        }
    };

    let img = match ImageReader::open(&args.src) {
        Ok(reader) => reader.decode(),
        Err(e) => {
            let result = JsonResult {
                code: 500,
                msg: "failed to read image".to_string(),
                override_flag: args.override_file,
                skip: true,
                src_path: args.src.display().to_string(),
                target_path: String::new(),
                ratio: None,
                src_size: Some(source_size),
                target_size: None,
                cost_time: start_time.elapsed().as_millis() as u64,
            };
            output_json(result);
            return;
        }
    };

    let img = match img {
        Ok(img) => img,
        Err(e) => {
            let result = JsonResult {
                code: 500,
                msg: "failed to decode image".to_string(),
                override_flag: args.override_file,
                skip: true,
                src_path: args.src.display().to_string(),
                target_path: String::new(),
                ratio: None,
                src_size: Some(source_size),
                target_size: None,
                cost_time: start_time.elapsed().as_millis() as u64,
            };
            output_json(result);
            return;
        }
    };

    let target_size_kb = args.compress_size;

    if args.dry_run {
        let (compressed, _quality) = binary_search_compress(&img, target_size_kb, format);
        let compressed_size_kb = (compressed.len() / 1024) as u32;
        let ratio = (compressed_size_kb as f64 / source_size as f64 * 100.0) as u32;

        let result = JsonResult {
            code: 200,
            msg: "dry run mode".to_string(),
            override_flag: args.override_file,
            skip: true,
            src_path: normalize_path(&args.src),
            target_path: String::new(),
            ratio: Some(ratio),
            src_size: Some(source_size),
            target_size: Some(compressed_size_kb),
            cost_time: start_time.elapsed().as_millis() as u64,
        };
        output_json(result);
    } else {
        let (compressed, _quality) = binary_search_compress(&img, target_size_kb, format);
        let compressed_size_kb = (compressed.len() / 1024) as u32;

        let output_path = if args.override_file {
            args.src.clone()
        } else {
            let parent = args.src.parent().unwrap_or(Path::new("."));
            let stem = args
                .src
                .file_stem()
                .unwrap_or_default()
                .to_str()
                .unwrap_or("image");
            let ext = args
                .src
                .extension()
                .unwrap_or_default()
                .to_str()
                .unwrap_or("jpg");
            parent.join(format!("{}_slim.{}", stem, ext))
        };

        let write_result = fs::write(&output_path, &compressed);

        if write_result.is_err() {
            let result = JsonResult {
                code: 500,
                msg: "failed to write output file".to_string(),
                override_flag: args.override_file,
                skip: true,
                src_path: args.src.display().to_string(),
                target_path: String::new(),
                ratio: None,
                src_size: Some(source_size),
                target_size: None,
                cost_time: start_time.elapsed().as_millis() as u64,
            };
            output_json(result);
            return;
        }

        let ratio = (compressed_size_kb as f64 / source_size as f64 * 100.0) as u32;

        let result = JsonResult {
            code: 200,
            msg: "OK".to_string(),
            override_flag: args.override_file,
            skip: false,
            src_path: args.src.display().to_string(),
            target_path: normalize_path(&output_path),
            ratio: Some(ratio),
            src_size: Some(source_size),
            target_size: Some(compressed_size_kb),
            cost_time: start_time.elapsed().as_millis() as u64,
        };
        output_json(result);
    }
}
