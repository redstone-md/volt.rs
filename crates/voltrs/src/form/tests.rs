use bytes::Bytes;
use serde::Deserialize;

use super::FormData;
use crate::file::File;

#[derive(Deserialize, Debug, PartialEq)]
struct Input {
    title: String,
    count: u32,
    done: bool,
    note: Option<String>,
    tags: Vec<String>,
}

#[test]
fn coerces_values() {
    let input: Input = super::from_bytes(b"title=Hello+world&count=3&tags[]=a&tags[]=b&note=").unwrap();
    assert_eq!(
        input,
        Input { title: "Hello world".into(), count: 3, done: false, note: None, tags: vec!["a".into(), "b".into()] }
    );
}

#[test]
fn reports_missing_fields() {
    let error = super::from_bytes::<Input>(b"count=1").unwrap_err();
    assert!(error.to_string().contains("title"));
}

#[derive(Deserialize, Debug, Default, PartialEq)]
#[serde(default)]
struct Filter {
    q: String,
    page: u32,
    archived: bool,
}

#[test]
fn absent_fields_take_serde_defaults() {
    let filter = super::from_bytes::<Filter>(b"page=2").unwrap();
    assert_eq!(filter, Filter { q: String::new(), page: 2, archived: false });
}

#[derive(Deserialize, Debug)]
struct Upload {
    title: String,
    file: File,
    cover: Option<File>,
    extra: Option<File>,
    files: Vec<File>,
    done: bool,
}

fn multipart(parts: &[(&str, Option<&str>, &str)]) -> FormData {
    let mut body = String::new();
    for (name, filename, data) in parts {
        body.push_str("--b\r\nContent-Disposition: form-data; name=\"");
        body.push_str(name);
        body.push('"');
        if let Some(filename) = filename {
            body.push_str(&format!("; filename=\"{filename}\"\r\nContent-Type: image/png"));
        }
        body.push_str("\r\n\r\n");
        body.push_str(data);
        body.push_str("\r\n");
    }
    body.push_str("--b--\r\n");
    FormData::multipart("multipart/form-data; boundary=b", &Bytes::from(body)).unwrap()
}

#[test]
fn decodes_files() {
    let form = multipart(&[
        ("title", None, "Hi"),
        ("file", Some("a.png"), "PNG"),
        ("cover", Some("c.png"), "C"),
        ("extra", Some(""), ""),
        ("files[]", Some("1.png"), "1"),
        ("files[]", Some("2.png"), "22"),
        ("done", None, "on"),
    ]);
    let upload: Upload = form.decode().unwrap();
    assert_eq!(upload.title, "Hi");
    assert_eq!((upload.file.name.as_str(), upload.file.filename.as_str()), ("file", "a.png"));
    assert_eq!(upload.file.content_type, "image/png");
    assert_eq!(&upload.file.bytes[..], b"PNG");
    assert_eq!(upload.cover.map(|f| f.len()), Some(1));
    assert!(upload.extra.is_none());
    assert_eq!(upload.files.iter().map(File::len).collect::<Vec<_>>(), [1, 2]);
    assert!(upload.done);
    assert_eq!(form.text("title"), Some("Hi"));
    assert_eq!(form.files("files").count(), 2);
}

#[derive(Deserialize, Debug, PartialEq)]
struct Meta {
    tags: Vec<String>,
    rating: u8,
}

#[derive(Deserialize, Debug)]
struct Nested {
    file: File,
    meta: Meta,
    extra: Option<Meta>,
    items: Vec<Meta>,
    labels: std::collections::BTreeMap<String, u8>,
}

#[test]
fn decodes_json_objects_next_to_files() {
    let form = multipart(&[
        ("file", Some("a.png"), "PNG"),
        ("meta", None, r#"{"tags":["a"],"rating":5}"#),
        ("items", None, r#"{"tags":[],"rating":1}"#),
        ("items", None, r#"{"tags":["b"],"rating":2}"#),
        ("labels", None, r#"{"x":1}"#),
    ]);
    let nested: Nested = form.decode().unwrap();
    assert_eq!(nested.meta, Meta { tags: vec!["a".into()], rating: 5 });
    assert!(nested.extra.is_none());
    assert_eq!(nested.items.iter().map(|m| m.rating).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(nested.labels.get("x"), Some(&1));
    assert_eq!(nested.file.filename, "a.png");
}

#[test]
fn reads_action_markers() {
    let form = FormData::urlencoded(b"%24ACTION_ID_greet=&%24volt_state=1&%24ACTION_KEY=k1&name=a");
    assert_eq!(form.marker().action.as_deref(), Some("greet"));
    assert!(form.marker().stateful);
    assert_eq!(form.iter().map(|(key, _)| key).collect::<Vec<_>>(), ["name"]);
    assert!(!FormData::urlencoded(b"name=a").marker().stateful);
}

#[test]
fn groups_many_distinct_keys_quickly() {
    let body: String = (0..50_000).map(|i| format!("k{i}=v&")).collect();
    let started = std::time::Instant::now();
    assert_eq!(super::parse_pairs(body.as_bytes()).len(), 50_000);
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
}

#[test]
fn rejects_text_for_files() {
    let form = multipart(&[("title", None, "Hi"), ("file", None, "not a file")]);
    let error = form.decode::<Upload>().unwrap_err().to_string();
    assert!(error.contains("expected a file for `file`"), "{error}");
    let missing = multipart(&[("title", None, "Hi")]).decode::<Upload>().unwrap_err().to_string();
    assert!(missing.contains("missing field `file`"), "{missing}");
}
