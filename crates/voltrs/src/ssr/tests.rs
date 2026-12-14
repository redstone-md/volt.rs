use super::*;

const BUNDLE: &str = r#"
globalThis.__VOLT__ = {
  wait: (ms) => new Promise((resolve) => setTimeout(() => resolve(ms), Number(ms))),
  text: (s) => new TextDecoder().decode(new TextEncoder().encode(s)),
  async read() {
const stream = new ReadableStream({
  pull(controller) {
    controller.enqueue(new TextEncoder().encode("ab"));
    controller.close();
  },
});
let out = "";
for await (const chunk of stream) out += new TextDecoder().decode(chunk);
return out;
  },
  stream(payload, sink) {
sink.shell(JSON.stringify({ status: 200 }));
sink.write(new TextEncoder().encode(payload));
return new Promise((resolve) => setTimeout(() => resolve(String(sink.write(new TextEncoder().encode("é")))), 30));
  },
  hang(payload, sink) {
return new Promise((resolve) => {
  sink.abort = (reason) => resolve(`aborted: ${reason}`);
});
  },
  stuck: () => new Promise(() => {}),
  async settleThenSchedule() {
setTimeout(() => (globalThis.flushed = (globalThis.flushed ?? 0) + 1));
return "settled";
  },
  flushed: () => String(globalThis.flushed ?? 0),
  async fetched(url) {
const response = await fetch(url, { method: "POST", body: "ping", headers: { "x-a": "1" } });
return `${response.status} ${response.headers.get("x-b")} ${await response.text()}`;
  },
  async refused(url) {
return fetch(url).then(() => "allowed", (error) => error.message);
  },
  async web() {
const url = new URL("../c/./d?x=1#h", "https://a.test:443/p/q/r");
url.searchParams.append("y", "2 3");
const out = [url.href, url.host, url.origin];
const headers = new Headers([["Set-Cookie", "a=1"], ["set-cookie", "b=2"], ["X-A", "1"], ["x-a", "2"]]);
out.push(headers.get("x-a"), headers.getSetCookie().join("|"));
const json = Response.json({ ok: true }, { status: 201 });
out.push(json.status, json.headers.get("content-type"), JSON.stringify(await json.clone().json()));
const form = new FormData();
form.append("name", "volt");
form.append("file", new Blob([new Uint8Array([1, 2, 3])], { type: "application/octet-stream" }), "f.bin");
const parsed = await new Request("https://a.test/", { method: "POST", body: form }).formData();
out.push(parsed.get("name"), parsed.get("file").name, (await parsed.get("file").bytes()).join(","));
const urlencoded = await new Response(new URLSearchParams({ a: "b c" })).formData();
out.push(urlencoded.get("a"), Response.redirect("https://a.test/x", 307).headers.get("location"));
return out.join(" ");
  },
  intl() {
const day = Date.UTC(2026, 11, 8, 14, 5, 9);
return [
  new Intl.NumberFormat("cs-CZ", { style: "currency", currency: "CZK" }).format(1234567.5),
  (1234.5).toLocaleString("de-DE"),
  new Intl.NumberFormat("en-US", { style: "percent", maximumFractionDigits: 1 }).format(0.1234),
  new Intl.DateTimeFormat("cs-CZ", { dateStyle: "full", timeZone: "UTC" }).format(day),
  new Date(day).toLocaleString("en-US", { timeZone: "UTC" }),
  new Intl.DateTimeFormat("pl", { month: "long", year: "numeric", timeZone: "UTC" }).format(day),
  new Intl.PluralRules("cs").select(3),
  new Intl.RelativeTimeFormat("sk", { numeric: "auto" }).format(-1, "day"),
  new Intl.ListFormat("de").format(["A", "B", "C"]),
  ["b", "Á", "a"].sort(new Intl.Collator("cs").compare).join(""),
  new Intl.DateTimeFormat("xx-YY").resolvedOptions().locale,
].join("|");
  },
  chunked() {
const decoder = new TextDecoder();
const bytes = new TextEncoder().encode("aé😀");
let out = "";
for (const byte of bytes) out += decoder.decode(new Uint8Array([byte]), { stream: true });
return out + decoder.decode() + new TextDecoder().decode(new TextEncoder().encode("x\ud800y"));
  },
};
"#;

fn engine(name: &str) -> Engine {
    engine_with(name, FetchOptions::default())
}

fn engine_with(name: &str, fetch: FetchOptions) -> Engine {
    let dir = std::env::temp_dir().join(format!("volt-ssr-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bundle = dir.join("server.js");
    std::fs::write(&bundle, BUNDLE).unwrap();
    let size = PoolSize::fixed(1);
    Engine::start(EngineOptions {
        bundle,
        size,
        memory_limit: 64 * 1024 * 1024,
        dev: false,
        fetch,
        function_source: true,
    })
    .unwrap()
}

/// Answers one HTTP request with the request's body and `x-a` header echoed back.
async fn echo_server() -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        let mut buffer = [0u8; 1024];
        while !String::from_utf8_lossy(&request).contains("ping") {
            let n = socket.read(&mut buffer).await.unwrap();
            request.extend_from_slice(&buffer[..n]);
        }
        let text = String::from_utf8_lossy(&request).to_ascii_lowercase();
        let echoed = if text.contains("x-a: 1") && text.starts_with("post / ") { "pong" } else { "bad" };
        let response = format!("HTTP/1.1 200 OK\r\nx-b: 2\r\ncontent-length: 4\r\nconnection: close\r\n\r\n{echoed}");
        socket.write_all(response.as_bytes()).await.unwrap();
    });
    format!("http://{address}/")
}

#[tokio::test]
async fn fetches_allowed_hosts() {
    let url = echo_server().await;
    let engine = engine_with("fetch", FetchOptions { allow: vec!["127.0.0.1".into()], ..FetchOptions::default() });
    assert_eq!(engine.call("fetched", url.clone()).await.unwrap(), "200 2 pong");
    let refused = engine_with("refused", FetchOptions::default()).call("refused", url).await.unwrap();
    assert!(refused.contains("non-public address"), "{refused}");
}

#[tokio::test]
async fn polyfills_fetch_types() {
    let out = engine("web").call("web", String::new()).await.unwrap();
    assert_eq!(
        out,
        "https://a.test/p/c/d?x=1&y=2+3#h a.test https://a.test 1, 2 a=1|b=2 201 application/json {\"ok\":true} \
         volt f.bin 1,2,3 b c https://a.test/x"
    );
}

#[tokio::test]
async fn intl_matches_icu() {
    let out = engine("intl").call("intl", String::new()).await.unwrap();
    let expected = [
        "1\u{a0}234\u{a0}567,50\u{a0}Kč",
        "1.234,5",
        "12.3%",
        "úterý 8. prosince 2026",
        "12/8/2026, 2:05:09 PM",
        "grudzień 2026",
        "few",
        "včera",
        "A, B und C",
        "aÁb",
        "en-US",
    ];
    assert_eq!(out.split('|').collect::<Vec<_>>(), expected);
}

#[tokio::test]
async fn interleaves_renders_waiting_on_timers() {
    let engine = engine("timers");
    let started = Instant::now();
    let calls: Vec<_> = (0..5)
        .map(|_| {
            let engine = engine.clone();
            tokio::spawn(async move { engine.call("wait", "200".into()).await })
        })
        .collect();
    for call in calls {
        assert_eq!(call.await.unwrap().unwrap(), "200");
    }
    let elapsed = started.elapsed();
    assert!(elapsed >= Duration::from_millis(200), "timers fired early: {elapsed:?}");
    assert!(elapsed < Duration::from_millis(800), "the worker ran the renders one by one: {elapsed:?}");
}

#[tokio::test]
async fn runs_timers_scheduled_after_a_render_settles() {
    let engine = engine("after");
    for _ in 0..3 {
        assert_eq!(engine.call("settleThenSchedule", String::new()).await.unwrap(), "settled");
    }
    assert_eq!(engine.call("flushed", String::new()).await.unwrap(), "3");
}

#[tokio::test]
async fn polyfills_encode_and_stream() {
    let engine = engine("polyfills");
    let text = "a é 😀 \u{2028}";
    assert_eq!(engine.call("text", text.into()).await.unwrap(), text);
    assert_eq!(engine.call("read", String::new()).await.unwrap(), "ab");
    assert_eq!(engine.call("chunked", String::new()).await.unwrap(), "aé😀x\u{fffd}y");
}

#[tokio::test]
async fn aborts_renders_that_cannot_settle() {
    let engine = engine("abort");
    let mut events = engine.stream("hang", String::new()).unwrap();
    assert!(matches!(events.recv().await, Some(StreamEvent::Done(Ok(out))) if out.starts_with("aborted: ")));
    let error = engine.call("stuck", String::new()).await.unwrap_err();
    assert!(error.message().contains("never settled"), "{}", error.message());
}

#[tokio::test]
async fn streams_events_in_order() {
    let engine = engine("stream");
    let mut events = engine.stream("stream", "<p>".into()).unwrap();
    assert!(matches!(events.recv().await, Some(StreamEvent::Shell(meta)) if meta.contains("200")));
    assert!(matches!(events.recv().await, Some(StreamEvent::Chunk(bytes)) if bytes == "<p>".as_bytes()));
    assert!(matches!(events.recv().await, Some(StreamEvent::Chunk(bytes)) if bytes == "é".as_bytes()));
    assert!(matches!(events.recv().await, Some(StreamEvent::Done(Ok(written))) if written == "true"));
}
