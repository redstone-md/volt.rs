use super::*;

fn images(formats: &[&str]) -> Images {
    let mut config = Config::default();
    config.images.formats = formats.iter().map(|f| (*f).to_owned()).collect();
    Images::new(&config, Path::new("/nonexistent"), 1).unwrap()
}

fn accept(value: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(header::ACCEPT, HeaderValue::from_str(value).unwrap());
    headers
}

#[test]
fn negotiates_formats_in_configured_order() {
    let both = images(&["image/avif", "image/webp"]);
    assert_eq!(both.negotiate(&accept("image/avif,image/webp,*/*")), Target::Avif);
    assert_eq!(both.negotiate(&accept("image/webp,*/*")), Target::WebP);
    assert_eq!(both.negotiate(&accept("image/avif;q=0, image/webp")), Target::WebP);
    assert_eq!(both.negotiate(&accept("*/*")), Target::Source);
    assert_eq!(both.negotiate(&HeaderMap::new()), Target::Source);
    assert_eq!(images(&["image/webp"]).negotiate(&accept("image/avif,image/webp")), Target::WebP);
    assert_eq!(images(&[]).negotiate(&accept("image/avif,image/webp")), Target::Source);
}

#[test]
fn keys_variants_by_policy() {
    let open = images(&["image/webp"]);
    let request = Request { source: Source::Local("/a.svg".into()), width: 64, quality: 75 };
    let key = |images: &Images| images.variant_key(Path::new("/a.svg"), SystemTime::UNIX_EPOCH, &request, Target::WebP);
    let mut config = Config::default();
    config.images.dangerously_allow_svg = true;
    let svg = Images::new(&config, Path::new("/nonexistent"), 1).unwrap();
    assert_ne!(key(&open), key(&svg));
    assert_eq!(key(&open), key(&images(&["image/webp"])));
}

#[test]
fn accepts_only_explicit_types() {
    assert!(accepts(&accept("image/avif,image/webp"), "image/avif"));
    assert!(!accepts(&accept("image/webp,image/*,*/*"), "image/avif"));
    assert!(!accepts(&accept("image/avif;q=0"), "image/avif"));
}

#[tokio::test]
async fn flights_wait_for_each_other_and_clean_up() {
    let flights = Flights::default();
    let first = flights.join("a".into()).await;
    drop(flights.join("b".into()).await);
    assert!(tokio::time::timeout(Duration::from_millis(50), flights.join("a".into())).await.is_err());
    drop(first);
    drop(flights.join("a".into()).await);
    assert!(flights.0.lock().unwrap().is_empty());
}

#[test]
fn validates_requests() {
    let images = images(&["image/webp"]);
    assert!(images.parse("url=%2Fa.png&w=100").is_err());
    assert!(images.parse("url=%2F%2Fevil.dev%2Fa.png&w=64").is_err());
    assert!(images.parse("url=https%3A%2F%2Fcdn.example.com%2Fa.png&w=64").is_err());
    assert!(images.parse("url=%2Fa.png&w=64&q=0").is_err());
    assert!(images.parse("url=%2Fa.png&w=64&q=61").is_err());
    assert_eq!(stem(Some("my photo\"; x")), "myphotox");
    assert_eq!(stem(None), "image");
}
