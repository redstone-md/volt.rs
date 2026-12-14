//! `ImageResponse` of `volt-rs/og` and `next/og`: node trees built from JSX in JavaScript, laid out and
//! drawn by takumi. Renders run one at a time on a thread of their own, so a busy share-image route
//! neither blocks the render workers nor holds more than one canvas in memory.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::thread;

use bytes::Bytes;
use serde::Deserialize;
use takumi::prelude::{
    Cache, FontOverride, FontResource, FontSource, FontStyle, Fonts, ImageSource, Node, OutputFormat, Quality,
    RenderOptions, Viewport,
};
use takumi::{render, write_image};

/// Geist, the font text falls back to when the response registers none of its own (SIL OFL 1.1).
const GEIST: &[u8] = include_bytes!("../assets/og/Geist-Variable.woff2");

/// Larger images are refused before a canvas is allocated: 16 megapixels, about 64 MB of RGBA.
const MAX_PIXELS: u64 = 16 * 1024 * 1024;

/// What `__volt_host.og` sends: the tree from `fromJsx`, its CSS, the size and format, and the fonts and
/// images it uses, whose bytes come as separate buffers referenced by index.
#[derive(Debug, Deserialize)]
pub struct OgRequest {
    node: serde_json::Value,
    #[serde(default)]
    css: Vec<String>,
    width: u32,
    height: u32,
    #[serde(default)]
    format: OgFormat,
    #[serde(default)]
    fonts: Vec<OgFont>,
    /// `src` URLs of images fetched in JavaScript, in buffer order after the fonts.
    #[serde(default)]
    images: Vec<String>,
}

#[derive(Debug, Default, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OgFormat {
    #[default]
    Png,
    Jpeg,
    Webp,
}

impl OgFormat {
    pub fn content_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
        }
    }
}

/// A font of the `fonts` option: its family name, weight and style; its bytes are a buffer.
#[derive(Debug, Deserialize)]
struct OgFont {
    name: String,
    #[serde(default)]
    weight: Option<f32>,
    #[serde(default)]
    style: Option<String>,
}

type Done = Box<dyn FnOnce(Result<(OgFormat, Bytes), String>) + Send>;

struct Job {
    request: OgRequest,
    buffers: Vec<Bytes>,
    done: Done,
}

/// Queues a render and calls `done` with the encoded image from the render thread.
pub fn spawn(
    request: OgRequest,
    buffers: Vec<Bytes>,
    done: impl FnOnce(Result<(OgFormat, Bytes), String>) + Send + 'static,
) {
    static QUEUE: OnceLock<flume::Sender<Job>> = OnceLock::new();
    let queue = QUEUE.get_or_init(|| {
        let (sender, jobs) = flume::unbounded::<Job>();
        let started = thread::Builder::new().name("volt-og".into()).spawn(move || {
            let fonts = default_fonts();
            for job in jobs.iter() {
                let result = draw(&fonts, &job.request, &job.buffers).map(|bytes| (job.request.format, bytes));
                (job.done)(result);
            }
        });
        if let Err(error) = started {
            crate::log::error(&format!("cannot start the image response thread: {error}"));
        }
        sender
    });
    if let Err(flume::SendError(job)) = queue.send(Job { request, buffers, done: Box::new(done) }) {
        (job.done)(Err("the image response thread is not running".into()));
    }
}

fn default_fonts() -> Fonts {
    let mut fonts = Fonts::default();
    if let Err(error) = fonts.register(FontResource::new(FontSource::from_static(GEIST))) {
        crate::log::error(&format!("cannot load the default image response font: {error}"));
    }
    fonts
}

/// Renders `request`: the default font plus the request's own, its fetched images and its CSS.
pub fn draw(defaults: &Fonts, request: &OgRequest, buffers: &[Bytes]) -> Result<Bytes, String> {
    let (width, height) = (request.width, request.height);
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(format!("ImageResponse size {width}x{height} is out of range"));
    }
    let node: Node = serde_json::from_value(request.node.clone()).map_err(|e| format!("invalid image tree: {e}"))?;
    let mut fonts = defaults.clone();
    for (font, bytes) in request.fonts.iter().zip(buffers) {
        let info = FontOverride {
            family_name: Some(font.name.as_str().into()),
            weight: font.weight,
            style: match font.style.as_deref() {
                Some("italic") => Some(FontStyle::italic()),
                _ => None,
            },
            ..FontOverride::default()
        };
        let resource = FontResource::new(bytes.to_vec()).override_info(info);
        fonts.register(resource).map_err(|e| format!("cannot load font `{}`: {e}", font.name))?;
    }
    let mut images = HashMap::new();
    for (src, bytes) in request.images.iter().zip(buffers.iter().skip(request.fonts.len())) {
        // An image that cannot be decoded is left out and drawn as nothing, as a browser shows a broken one.
        if let Ok(image) = ImageSource::from_bytes(bytes) {
            images.insert(Arc::<str>::from(src.as_str()), image);
        }
    }
    let options = RenderOptions::builder()
        .viewport(Viewport::new((width, height)))
        .node(node)
        .fonts(&fonts)
        .images(images)
        .stylesheet(Cache::shared().parse_stylesheet(request.css.clone()))
        .build();
    let image = render(options).map_err(|e| format!("cannot render the image: {e}"))?;
    let format = match request.format {
        OgFormat::Png => OutputFormat::Png,
        OgFormat::Jpeg => OutputFormat::Jpeg { quality: Quality::default() },
        OgFormat::Webp => OutputFormat::WebP { quality: Quality::default() },
    };
    let mut out = Vec::new();
    write_image(&image, &mut out, format).map_err(|e| format!("cannot encode the image: {e}"))?;
    Ok(out.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(node: serde_json::Value, width: u32, height: u32) -> OgRequest {
        serde_json::from_value(serde_json::json!({ "node": node, "width": width, "height": height })).unwrap()
    }

    #[test]
    fn draws_text_as_png() {
        let node = serde_json::json!({
            "type": "container",
            "style": { "display": "flex", "width": "100%", "height": "100%", "background": "#123", "color": "white" },
            "children": [{ "type": "text", "text": "volt" }],
        });
        let png = draw(&default_fonts(), &request(node, 120, 60), &[]).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    }

    #[test]
    fn refuses_oversized_canvases() {
        let node = serde_json::json!({ "type": "container" });
        let error = draw(&default_fonts(), &request(node, 100_000, 100_000), &[]).unwrap_err();
        assert!(error.contains("out of range"), "{error}");
    }
}
