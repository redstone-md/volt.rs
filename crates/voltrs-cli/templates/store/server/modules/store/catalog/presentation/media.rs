//! Generated artwork for demo products, so the template needs no image files or outside image hosts. Replace the
//! image URLs of real products with your own files or CDN.

use voltrs::http::{HeaderValue, header};
use voltrs::prelude::*;

/// A soft gradient composition whose colours and layout come from a hash of the name: the same name always draws
/// the same picture.
#[get("/media/placeholder/[name]")]
async fn placeholder(ctx: Ctx) -> Response {
    let name = ctx.param("name").unwrap_or_default();
    let hash = name.bytes().fold(2_166_136_261u32, |h, b| (h ^ u32::from(b)).wrapping_mul(16_777_619));
    let hue = hash % 360;
    let accent = (hue + 40 + (hash >> 9) % 80) % 360;
    let (cx, cy) = (30 + (hash >> 3) % 40, 30 + (hash >> 6) % 40);
    let radius = 22 + (hash >> 12) % 14;
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 125" preserveAspectRatio="xMidYMid slice">
<defs>
<linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="hsl({hue} 45% 92%)"/><stop offset="1" stop-color="hsl({accent} 55% 82%)"/></linearGradient>
<radialGradient id="orb" cx="35%" cy="30%" r="70%"><stop offset="0" stop-color="hsl({accent} 90% 88%)"/><stop offset="1" stop-color="hsl({hue} 70% 52%)"/></radialGradient>
<filter id="blur"><feGaussianBlur stdDeviation="6"/></filter>
</defs>
<rect width="100" height="125" fill="url(#bg)"/>
<ellipse cx="{cx}" cy="{shadow}" rx="{radius}" ry="5" fill="hsl({hue} 40% 40% / .25)" filter="url(#blur)"/>
<circle cx="{cx}" cy="{cy}" r="{radius}" fill="url(#orb)"/>
<circle cx="{ring_x}" cy="{ring_y}" r="{ring}" fill="none" stroke="hsl({hue} 60% 98% / .7)" stroke-width="1.2"/>
</svg>"##,
        shadow = cy + radius + 18,
        ring_x = 100 - cx,
        ring_y = 125 - cy,
        ring = radius / 2 + 6,
    );
    Response::new(StatusCode::OK, svg)
        .header(header::CONTENT_TYPE, HeaderValue::from_static("image/svg+xml"))
        .header(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=31536000, immutable"))
}
