use super::*;

/// How far into the output an `<html>` tag is looked for before treating it as a fragment.
pub(super) const DOCUMENT_PROBE: usize = 1024;
pub(super) const HEAD_END: &[u8] = b"</head>";
pub(super) const BODY_START: &[u8] = b"<body";
pub(super) const BODY_END: &[u8] = b"</body>";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    Undecided,
    /// The root layout renders `<html>`: additions go before `</head>` and the last `</body>`.
    Document,
    /// Output without `<html>` is wrapped in a document with a `#__volt` container.
    Fragment,
}

/// Inserts the head additions (stylesheets, preloads) and the body additions (state, entry script)
/// into HTML that may arrive in arbitrary chunks. Markers split across chunks are found by holding
/// back a few bytes, and everything from the last `</body>` is held until the stream ends, since
/// React writes the closing tags only after every Suspense boundary has completed.
#[derive(Debug)]
pub struct Splice {
    pub(super) head: Option<String>,
    pub(super) body: String,
    pub(super) lang: String,
    pub(super) shape: Shape,
    pub(super) pending: Vec<u8>,
}

impl Splice {
    pub fn new(head: String, body: String) -> Self {
        Self { head: Some(head), body, lang: String::new(), shape: Shape::Undecided, pending: Vec::new() }
    }

    /// Sets the `lang` attribute of the `<html>` element that wraps fragment output.
    pub fn lang(mut self, lang: &str) -> Self {
        self.lang = lang.to_owned();
        self
    }

    /// Accepts the next chunk and returns the bytes that can be sent now.
    pub fn push(&mut self, chunk: &[u8]) -> Vec<u8> {
        self.pending.extend_from_slice(chunk);
        self.process(false)
    }

    /// Returns the remaining bytes once the output is complete.
    pub fn finish(&mut self) -> Vec<u8> {
        self.process(true)
    }

    /// Returns the remaining bytes of output that stopped early, closing the document React did not close.
    pub fn cut(&mut self) -> Vec<u8> {
        let mut out = self.process(true);
        if self.shape == Shape::Document && !out.trim_ascii_end().ends_with(b"</html>") {
            out.extend_from_slice(b"</body></html>");
        }
        out
    }

    pub(super) fn process(&mut self, end: bool) -> Vec<u8> {
        let mut out = Vec::new();
        if self.shape == Shape::Undecided && !self.decide(&mut out, end) {
            return out;
        }
        match self.shape {
            Shape::Fragment => {
                out.append(&mut self.pending);
                if end {
                    out.extend_from_slice(b"</div>");
                    out.extend_from_slice(self.body.as_bytes());
                    out.extend_from_slice(b"</body></html>");
                }
            }
            _ => self.document(&mut out, end),
        }
        out
    }

    /// Picks the shape once enough output is known; returns whether it is decided.
    pub(super) fn decide(&mut self, out: &mut Vec<u8>, end: bool) -> bool {
        let start = self.pending.iter().position(|b| !b.is_ascii_whitespace()).unwrap_or(self.pending.len());
        let probe = &self.pending[start..self.pending.len().min(start + DOCUMENT_PROBE)];
        let html = memchr::memmem::find(probe, b"<html").is_some();
        if !html && !end && probe.len() < DOCUMENT_PROBE {
            return false;
        }
        if !probe.get(..9).is_some_and(|p| p.eq_ignore_ascii_case(b"<!doctype")) {
            out.extend_from_slice(b"<!DOCTYPE html>");
        }
        if html {
            self.shape = Shape::Document;
        } else {
            self.shape = Shape::Fragment;
            match self.lang.as_str() {
                "" => out.extend_from_slice(b"<html><head>"),
                lang => out.extend_from_slice(format!("<html lang=\"{}\"><head>", escape_html(lang)).as_bytes()),
            }
            out.extend_from_slice(self.head.take().unwrap_or_default().as_bytes());
            out.extend_from_slice(b"</head><body><div id=\"__volt\">");
        }
        true
    }

    pub(super) fn document(&mut self, out: &mut Vec<u8>, end: bool) {
        if let Some(head) = self.head.take() {
            let body = memchr::memmem::find(&self.pending, BODY_START);
            let close = memchr::memmem::find(&self.pending, HEAD_END).filter(|at| body.is_none_or(|b| *at < b));
            match (close, body) {
                (Some(at), _) => {
                    out.extend(self.pending.drain(..at));
                    out.extend_from_slice(head.as_bytes());
                }
                (_, Some(at)) => {
                    out.extend(self.pending.drain(..at));
                    out.extend_from_slice(b"<head>");
                    out.extend_from_slice(head.as_bytes());
                    out.extend_from_slice(b"</head>");
                }
                (None, None) if end => {
                    out.append(&mut self.pending);
                    out.extend_from_slice(b"<head>");
                    out.extend_from_slice(head.as_bytes());
                    out.extend_from_slice(b"</head>");
                }
                (None, None) => {
                    self.head = Some(head);
                    let keep = HEAD_END.len().max(BODY_START.len()) - 1;
                    out.extend(self.pending.drain(..self.pending.len().saturating_sub(keep)));
                    return;
                }
            }
        }
        if end {
            if self.pending.starts_with(BODY_END) {
                out.extend_from_slice(self.body.as_bytes());
                out.append(&mut self.pending);
            } else {
                out.append(&mut self.pending);
                out.extend_from_slice(self.body.as_bytes());
            }
            return;
        }
        let keep = match memchr::memmem::rfind(&self.pending, BODY_END) {
            Some(at) => self.pending.len() - at,
            None => BODY_END.len() - 1,
        };
        out.extend(self.pending.drain(..self.pending.len().saturating_sub(keep)));
    }
}
