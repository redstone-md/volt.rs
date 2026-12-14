use super::*;

/// The Intl data split once per process: the shared part and one JSON document per locale.
pub(super) struct IntlData {
    pub(super) meta: String,
    pub(super) locales: std::collections::HashMap<String, String>,
}

pub(super) fn intl_data() -> &'static IntlData {
    static DATA: std::sync::OnceLock<IntlData> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        let mut value: serde_json::Value = serde_json::from_str(INTL_DATA).expect("intl-data.json is valid JSON");
        let locales = value
            .as_object_mut()
            .and_then(|o| o.remove("locales"))
            .and_then(|l| match l {
                serde_json::Value::Object(map) => Some(map),
                _ => None,
            })
            .unwrap_or_default();
        if let Some(object) = value.as_object_mut() {
            object.insert("locales".into(), locales.keys().cloned().collect::<Vec<_>>().into());
        }
        IntlData {
            meta: value.to_string(),
            locales: locales.into_iter().map(|(tag, data)| (tag, data.to_string())).collect(),
        }
    })
}

/// The IANA name of the zone `Date` uses for local time: `TZ`, else the `/etc/localtime` link, else UTC.
pub(super) fn local_time_zone() -> String {
    if let Some(zone) = std::env::var("TZ").ok().map(|z| z.trim_start_matches(':').to_owned()).filter(|z| !z.is_empty())
    {
        return zone;
    }
    std::fs::read_link("/etc/localtime")
        .ok()
        .and_then(|target| {
            let target = target.to_string_lossy().into_owned();
            target.split_once("zoneinfo/").map(|(_, zone)| zone.to_owned())
        })
        .unwrap_or_else(|| "UTC".to_owned())
}

/// The `{ shell, write }` object a streaming render reports its output to.
pub(super) fn sink_object<'js>(ctx: &Ctx<'js>, sink: &Arc<Sink>) -> rquickjs::Result<Object<'js>> {
    let object = Object::new(ctx.clone())?;
    object.set("body", TypedArray::<u8>::new(ctx.clone(), sink.body.to_vec())?)?;
    let shell = sink.clone();
    object.set("shell", Function::new(ctx.clone(), move |meta: String| shell.send(StreamEvent::Shell(meta)))?)?;
    let write = sink.clone();
    object.set(
        "write",
        Function::new(ctx.clone(), move |chunk: TypedArray<'js, u8>| {
            // SAFETY: the bytes are copied before any JavaScript runs again.
            let bytes = unsafe { chunk.as_bytes() }.map(Bytes::copy_from_slice).unwrap_or_default();
            write.send(StreamEvent::Chunk(bytes))
        })?,
    )?;
    Ok(object)
}

/// Starts `fetch` requests for one worker and reports them back to it.
pub(super) struct FetchClient {
    pub(super) fetcher: Fetcher,
    pub(super) done: flume::Sender<Fetched>,
    pub(super) fetching: Rc<Cell<usize>>,
}

pub(super) fn install_host<'js>(ctx: &Ctx<'js>, env: &str, client: FetchClient) -> rquickjs::Result<()> {
    let host = Object::new(ctx.clone())?;
    host.set("env", env)?;
    // Ids of `fetch` requests and image renders, which share `__volt_fetched` to deliver their results.
    let next = Rc::new(Cell::new(0u32));
    #[cfg(feature = "og")]
    install_og(ctx, &host, &client, next.clone())?;
    // `fetch(request, body)` returns an id; the response arrives later through `__volt_fetched`.
    host.set(
        "fetch",
        Function::new(ctx.clone(), move |ctx: Ctx<'js>, request: String, body: Value<'js>| -> rquickjs::Result<u32> {
            let request: FetchRequest = serde_json::from_str(&request)
                .map_err(|e| rquickjs::Exception::throw_type(&ctx, &format!("invalid fetch request: {e}")))?;
            let body = match TypedArray::<u8>::from_value(body) {
                // SAFETY: the bytes are copied before any JavaScript runs again.
                Ok(array) => unsafe { array.as_bytes() }.map(Bytes::copy_from_slice).unwrap_or_default(),
                Err(_) => Bytes::new(),
            };
            let id = next.get().wrapping_add(1);
            next.set(id);
            client.fetching.set(client.fetching.get() + 1);
            let done = client.done.clone();
            client.fetcher.spawn(request, body, move |result| {
                let _ = done.send(Fetched { id, result });
            });
            Ok(id)
        })?,
    )?;
    host.set(
        "log",
        Function::new(ctx.clone(), |level: String, message: String| {
            crate::log::js(&level, &message);
        })?,
    )?;
    // Native UTF-8 conversions for TextEncoder and TextDecoder, which React calls for every chunk it writes.
    host.set(
        "encode",
        Function::new(ctx.clone(), |ctx: Ctx<'js>, text: rquickjs::String<'js>| -> rquickjs::Result<Value<'js>> {
            match text.to_string() {
                Ok(text) => TypedArray::<u8>::new(ctx, text.into_bytes()).map(|array| array.into_value()),
                // Lone surrogates have no UTF-8 form: the JavaScript encoder replaces them.
                Err(_) => Ok(Value::new_null(ctx)),
            }
        })?,
    )?;
    host.set(
        "decode",
        Function::new(ctx.clone(), |bytes: TypedArray<'js, u8>| {
            // SAFETY: the bytes are read before any JavaScript runs again.
            unsafe { bytes.as_bytes() }.map(|b| String::from_utf8_lossy(b).into_owned()).unwrap_or_default()
        })?,
    )?;
    let epoch = Instant::now();
    let base = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64() * 1000.0)
        .unwrap_or_default();
    host.set("now", Function::new(ctx.clone(), move || base + epoch.elapsed().as_secs_f64() * 1000.0)?)?;
    host.set("intlMeta", Function::new(ctx.clone(), || intl_data().meta.clone())?)?;
    host.set(
        "intl",
        Function::new(ctx.clone(), |tag: String| {
            intl_data().locales.get(&tag).cloned().unwrap_or_else(|| "null".into())
        })?,
    )?;
    let zone = local_time_zone();
    host.set("timeZone", Function::new(ctx.clone(), move || zone.clone())?)?;
    ctx.globals().set("__volt_host", host)
}

/// `og(request, buffers)` queues an `ImageResponse` render and returns an id, like `fetch`: the image arrives
/// through `__volt_fetched` as the body of a response.
#[cfg(feature = "og")]
fn install_og<'js>(
    ctx: &Ctx<'js>,
    host: &Object<'js>,
    client: &FetchClient,
    next: Rc<Cell<u32>>,
) -> rquickjs::Result<()> {
    let (done, fetching) = (client.done.clone(), client.fetching.clone());
    let og = move |ctx: Ctx<'js>, request: String, buffers: rquickjs::Array<'js>| -> rquickjs::Result<u32> {
        let request: crate::og::OgRequest = serde_json::from_str(&request)
            .map_err(|e| rquickjs::Exception::throw_type(&ctx, &format!("invalid ImageResponse: {e}")))?;
        let mut bytes = Vec::with_capacity(buffers.len());
        for buffer in buffers.iter::<TypedArray<'js, u8>>() {
            let buffer = buffer?;
            // SAFETY: the bytes are copied before any JavaScript runs again.
            bytes.push(unsafe { buffer.as_bytes() }.map(Bytes::copy_from_slice).unwrap_or_default());
        }
        let id = next.get().wrapping_add(1);
        next.set(id);
        fetching.set(fetching.get() + 1);
        let done = done.clone();
        crate::og::spawn(request, bytes, move |result| {
            let result = result.map(|(format, body)| {
                let headers = vec![("content-type".to_owned(), format.content_type().to_owned())];
                let head = FetchResponse {
                    status: 200,
                    status_text: "OK".into(),
                    headers,
                    url: String::new(),
                    redirected: false,
                };
                (head, body)
            });
            let _ = done.send(Fetched { id, result });
        });
        Ok(id)
    };
    host.set("og", Function::new(ctx.clone(), og)?)
}

pub(super) fn describe<'js>(ctx: &Ctx<'js>, error: rquickjs::Error) -> String {
    match CaughtError::from_error(ctx, error) {
        CaughtError::Exception(exception) => {
            let message = exception.message().unwrap_or_default();
            match exception.stack() {
                Some(stack) if !stack.is_empty() => format!("{message}\n{stack}"),
                _ => message,
            }
        }
        other => other.to_string(),
    }
}
