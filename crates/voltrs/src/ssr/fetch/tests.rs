use super::*;

#[test]
fn applies_the_allow_list() {
    let open = FetchOptions::default();
    assert_eq!(open.permits("example.com", 443), Some(false));
    let listed = FetchOptions { allow: vec!["*.example.com".into(), "localhost:4000".into()], ..open };
    assert_eq!(listed.permits("api.example.com", 443), Some(true));
    assert_eq!(listed.permits("example.com", 443), None);
    assert_eq!(listed.permits("localhost", 4000), Some(true));
    assert_eq!(listed.permits("localhost", 4001), None);
    let any = FetchOptions { allow: vec!["*".into()], ..FetchOptions::default() };
    assert_eq!(any.permits("10.0.0.1", 80), Some(true));
}

#[test]
fn recognizes_public_addresses() {
    for private in
        ["127.0.0.1", "10.1.2.3", "192.168.0.1", "169.254.169.254", "100.64.0.1", "::1", "fd00::1", "fec0::1"]
    {
        assert!(!is_public(private.parse().unwrap()), "{private}");
    }
    for public in ["93.184.216.34", "2606:4700::1111"] {
        assert!(is_public(public.parse().unwrap()), "{public}");
    }
}

#[test]
fn resolves_redirects() {
    let base: Uri = "https://a.test/x/y?q".parse().unwrap();
    assert_eq!(resolve(&base, "/z").unwrap().to_string(), "https://a.test/z");
    assert_eq!(resolve(&base, "z").unwrap().to_string(), "https://a.test/x/z");
    assert_eq!(resolve(&base, "http://b.test/").unwrap().to_string(), "http://b.test/");
    assert_eq!(resolve(&base, "?page=2").unwrap().to_string(), "https://a.test/x/y?page=2");
}
