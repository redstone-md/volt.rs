use quick_xml::Reader;
use quick_xml::events::Event;
use voltrs::prelude::*;

/// A parsed XML element. CommerceML files are a few megabytes, so a small in-memory tree keeps the mapping code
/// plain while quick-xml does the parsing.
#[derive(Debug, Default)]
pub struct Element {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<Element>,
    pub text: String,
}

impl Element {
    pub fn parse(xml: &[u8]) -> Result<Element> {
        let mut reader = Reader::from_reader(xml);
        reader.config_mut().trim_text(true);
        let mut stack = vec![Element::default()];
        let mut buf = Vec::new();
        loop {
            let event = reader.read_event_into(&mut buf).map_err(|e| Error::bad_request(format!("bad xml: {e}")))?;
            match event {
                Event::Start(start) => stack.push(Self::open(&start)?),
                Event::Empty(start) => {
                    let element = Self::open(&start)?;
                    Self::last(&mut stack)?.children.push(element);
                }
                Event::Text(text) => {
                    let text = text.decode().map_err(|e| Error::bad_request(format!("bad xml: {e}")))?;
                    Self::last(&mut stack)?.text.push_str(&quick_xml::escape::unescape(&text).unwrap_or(text.clone()));
                }
                Event::CData(data) => Self::last(&mut stack)?.text.push_str(&String::from_utf8_lossy(&data)),
                Event::GeneralRef(reference) => {
                    let name = String::from_utf8_lossy(&reference);
                    let resolved =
                        quick_xml::escape::unescape(&format!("&{name};")).map(|s| s.into_owned()).unwrap_or_default();
                    Self::last(&mut stack)?.text.push_str(&resolved);
                }
                Event::End(_) => {
                    let element = stack.pop().ok_or_else(|| Error::bad_request("bad xml"))?;
                    Self::last(&mut stack)?.children.push(element);
                }
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
        let mut root = stack.pop().ok_or_else(|| Error::bad_request("bad xml"))?;
        root.children.pop().ok_or_else(|| Error::bad_request("empty xml"))
    }

    fn open(start: &quick_xml::events::BytesStart) -> Result<Element> {
        let name = String::from_utf8_lossy(start.local_name().as_ref()).into_owned();
        let attributes = start
            .attributes()
            .filter_map(|a| a.ok())
            .map(|a| {
                let key = String::from_utf8_lossy(a.key.local_name().as_ref()).into_owned();
                let value = a.unescape_value().map(|v| v.into_owned()).unwrap_or_default();
                (key, value)
            })
            .collect();
        Ok(Element { name, attributes, ..Default::default() })
    }

    fn last(stack: &mut [Element]) -> Result<&mut Element> {
        stack.last_mut().ok_or_else(|| Error::bad_request("bad xml"))
    }

    pub fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.name == name)
    }

    pub fn children<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// Follows a path of child names, e.g. `["Каталог", "Товары"]`.
    pub fn at(&self, path: &[&str]) -> Option<&Element> {
        path.iter().try_fold(self, |element, name| element.child(name))
    }

    /// Trimmed text of a child, `None` when missing or empty.
    pub fn text_of(&self, name: &str) -> Option<String> {
        self.child(name).map(|c| c.text.trim().to_owned()).filter(|t| !t.is_empty())
    }

    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}
