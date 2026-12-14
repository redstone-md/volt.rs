use super::*;
use image::{Rgb, RgbImage, Rgba, RgbaImage};

const LIMITS: Limits = Limits { max_pixels: 10_000_000, max_dimension: 8192 };

fn png(width: u32, height: u32) -> Vec<u8> {
    let image = RgbaImage::from_fn(width, height, |x, y| Rgba([(x % 256) as u8, (y % 256) as u8, 90, 255]));
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, ImageFormat::Png).unwrap();
    out.into_inner()
}

fn jpeg(width: u32, height: u32) -> Vec<u8> {
    let image = RgbImage::from_fn(width, height, |x, y| Rgb([(x * 7 % 256) as u8, (y * 3 % 256) as u8, 128]));
    let mut out = Cursor::new(Vec::new());
    image.write_with_encoder(JpegEncoder::new_with_quality(&mut out, 80)).unwrap();
    out.into_inner()
}

fn transform(width: u32, target: Target) -> Transform {
    Transform { width, quality: 75, target, limits: LIMITS }
}

fn size(bytes: &[u8]) -> (u32, u32) {
    ImageReader::new(Cursor::new(bytes)).with_guessed_format().unwrap().into_dimensions().unwrap()
}

#[test]
fn resizes_and_converts() {
    let webp = transform(64, Target::WebP).apply(png(200, 100)).unwrap();
    assert_eq!(content_type(&webp), Some("image/webp"));
    assert_eq!(size(&webp), (64, 32));
    let avif = transform(64, Target::Avif).apply(png(200, 100)).unwrap();
    assert_eq!(content_type(&avif), Some("image/avif"));
    let same = transform(640, Target::Source).apply(jpeg(100, 50)).unwrap();
    assert_eq!(content_type(&same), Some("image/jpeg"));
    assert_eq!(size(&same), (100, 50));
}

#[test]
fn refuses_oversized_sources() {
    let small = Limits { max_pixels: 1000, max_dimension: 8192 };
    let error = Transform { limits: small, ..transform(64, Target::Source) }.apply(png(100, 100)).unwrap_err();
    assert_eq!(error.status(), http::StatusCode::BAD_REQUEST);
    let narrow = Limits { max_pixels: 1_000_000, max_dimension: 50 };
    assert!(Transform { limits: narrow, ..transform(64, Target::Source) }.apply(png(100, 10)).is_err());
}

#[test]
fn passes_through_what_it_cannot_improve() {
    let svg = b"<?xml version=\"1.0\"?><svg xmlns=\"http://www.w3.org/2000/svg\"/>".to_vec();
    assert!(is_svg(&svg));
    assert_eq!(content_type(&svg), Some("image/svg+xml"));
    assert!(transform(64, Target::WebP).apply(b"not an image".to_vec()).is_err());
}

#[test]
fn builds_blur_placeholders() {
    let blur = blur_placeholder(&png(400, 200)).unwrap();
    assert_eq!((blur.width, blur.height), (8, 4));
    assert!(blur.data_url.starts_with("data:image/png;base64,"));
    assert!(blur_placeholder(b"<svg/>").is_none());
}
