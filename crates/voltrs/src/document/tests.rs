use super::*;

#[test]
fn escapes_script_json() {
    assert_eq!(script_json(&"</script>"), "\"\\u003c/script>\"");
}

#[test]
fn preloads_fonts() {
    let mut manifest = Manifest::default();
    manifest.client.fonts = vec!["/_volt/static/media/a-1.woff2".into()];
    manifest.client.css = vec!["/_volt/static/css/app.css".into()];
    let state = PageState {
        route: "/".into(),
        pathname: "/".into(),
        search: String::new(),
        params: Value::Null,
        search_params: Value::Null,
        data: Value::Null,
        status: 200,
        error: None,
        action: None,
        not_found: None,
        access: None,
        denied: None,
        global_error: false,
        build_id: String::new(),
        site: Site { name: String::new(), url: String::new() },
        locale: "en".into(),
        export: false,
        slots: BTreeMap::new(),
        flight: None,
        retain: false,
        tags: Vec::new(),
        request: None,
    };
    let head =
        Document { manifest: &manifest, route: None, state: &state, dev: false, base_path: "", inserted: "" }.head();
    assert!(head.starts_with(
        "<link rel=\"preload\" href=\"/_volt/static/media/a-1.woff2\" as=\"font\" type=\"font/woff2\" crossorigin=\"\">"
    ));
}

fn spliced(chunks: &[&str]) -> String {
    let mut splice = Splice::new("[H]".into(), "[B]".into());
    let mut out = Vec::new();
    for chunk in chunks {
        out.extend(splice.push(chunk.as_bytes()));
    }
    out.extend(splice.finish());
    String::from_utf8(out).unwrap()
}

#[test]
fn splices_documents_and_fragments() {
    let page = "<!DOCTYPE html><html><head><title>t</title></head><body><p>é</p></body></html>";
    assert_eq!(
        spliced(&[page]),
        "<!DOCTYPE html><html><head><title>t</title>[H]</head><body><p>é</p>[B]</body></html>"
    );
    assert_eq!(
        spliced(&["<html><body>x</body></html>"]),
        "<!DOCTYPE html><html><head>[H]</head><body>x[B]</body></html>"
    );
    assert_eq!(
        spliced(&["<p>x</p>"]),
        "<!DOCTYPE html><html><head>[H]</head><body><div id=\"__volt\"><p>x</p></div>[B]</body></html>"
    );
}

#[test]
fn splices_markers_split_across_chunks() {
    let page = "<!DOCTYPE html><html><head></head><body><div>a</div><script>x</script></body></html>";
    let whole = spliced(&[page]);
    for at in 1..page.len() {
        assert_eq!(spliced(&[&page[..at], &page[at..]]), whole, "split at {at}");
    }
    let bytes: Vec<String> = page.chars().map(String::from).collect();
    assert_eq!(spliced(&bytes.iter().map(String::as_str).collect::<Vec<_>>()), whole);
}

#[test]
fn holds_only_the_final_body_end() {
    let mut splice = Splice::new(String::new(), "[B]".into());
    let first = splice.push(b"<!DOCTYPE html><html><head></head><body><p>shell</p><template></template>");
    assert!(String::from_utf8_lossy(&first).contains("shell"));
    let late = splice.push(b"<div hidden id=\"S:0\">late</div></body></html>");
    assert!(String::from_utf8_lossy(&late).contains("late"));
    assert_eq!(splice.finish(), b"[B]</body></html>");
}

#[test]
fn closes_cut_documents() {
    let mut splice = Splice::new(String::new(), "[B]".into());
    let mut out = splice.push(b"<!DOCTYPE html><html><head></head><body><p>shell</p>");
    out.extend(splice.cut());
    assert!(out.ends_with(b"<p>shell</p>[B]</body></html>"));
}
