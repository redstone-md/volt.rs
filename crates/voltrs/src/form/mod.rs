//! Lenient form deserializer for progressive-enhancement forms, over `application/x-www-form-urlencoded`
//! and `multipart/form-data` bodies. String values are parsed into the field's type; missing booleans
//! become `false`; file parts deserialize into [`File`].

use std::collections::HashMap;

use bytes::Bytes;
use serde::de::DeserializeOwned;

use crate::file::File;

mod de;

use self::de::Form;

#[derive(Debug)]
pub struct FormError(String);

impl FormError {
    /// The field named by a "missing field" error.
    fn missing_field(&self) -> Option<String> {
        let rest = self.0.strip_prefix("missing field `")?;
        rest.strip_suffix('`').map(str::to_owned)
    }

    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl std::fmt::Display for FormError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FormError {}

impl serde::de::Error for FormError {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Self(msg.to_string())
    }
}

/// Parses urlencoded pairs, grouping repeated keys and stripping a trailing `[]`.
pub fn parse_pairs(body: &[u8]) -> Vec<(String, Vec<String>)> {
    pairs(body).entries
}

fn pairs(body: &[u8]) -> Fields<String> {
    let mut fields = Fields::default();
    for pair in body.split(|b| *b == b'&').filter(|p| !p.is_empty()) {
        let mut parts = pair.splitn(2, |b| *b == b'=');
        let key = decode(parts.next().unwrap_or_default());
        let value = decode(parts.next().unwrap_or_default());
        fields.push(key, value);
    }
    fields
}

fn decode(raw: &[u8]) -> String {
    let spaced: Vec<u8> = raw.iter().map(|b| if *b == b'+' { b' ' } else { *b }).collect();
    percent_encoding::percent_decode(&spaced).decode_utf8_lossy().into_owned()
}

/// Hidden fields React renders into a form whose action is a volt action (`$$FORM_ACTION`).
#[derive(Debug, Clone, Default)]
pub(crate) struct ActionMarker {
    /// `$ACTION_ID_<name>`: the action a form posted to a page URL (`permalink`) belongs to.
    pub action: Option<String>,
    /// `$volt_state`: the form is driven by volt's `useActionState`, which reads the result back.
    pub stateful: bool,
}

/// Ordered fields with repeated keys grouped, skipping framework-internal keys. The index keeps
/// grouping linear so a body with many distinct keys cannot burn quadratic CPU.
struct Fields<T> {
    entries: Vec<(String, Vec<T>)>,
    index: HashMap<String, usize>,
    marker: ActionMarker,
}

impl<T> Default for Fields<T> {
    fn default() -> Self {
        Self { entries: Vec::new(), index: HashMap::new(), marker: ActionMarker::default() }
    }
}

impl<T> Fields<T> {
    fn push(&mut self, key: String, value: T) {
        let key = key.strip_suffix("[]").map(str::to_owned).unwrap_or(key);
        if let Some(action) = key.strip_prefix("$ACTION_ID_") {
            self.marker.action = Some(action.to_owned());
            return;
        }
        if key == "$volt_state" {
            self.marker.stateful = true;
        }
        if key.starts_with("$volt") || key.starts_with("$ACTION") {
            return;
        }
        match self.index.get(&key) {
            Some(&at) => self.entries[at].1.push(value),
            None => {
                self.index.insert(key.clone(), self.entries.len());
                self.entries.push((key, vec![value]));
            }
        }
    }

    fn map<U>(self, f: impl Fn(T) -> U) -> Fields<U> {
        let entries =
            self.entries.into_iter().map(|(key, values)| (key, values.into_iter().map(&f).collect())).collect();
        Fields { entries, index: self.index, marker: self.marker }
    }
}

pub fn from_bytes<T: DeserializeOwned>(body: &[u8]) -> Result<T, FormError> {
    FormData::urlencoded(body).decode()
}

/// A submitted form field value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormValue {
    Text(String),
    File(File),
}

/// Parsed form body (urlencoded or multipart) with text fields and uploaded files.
#[derive(Debug, Clone, Default)]
pub struct FormData {
    fields: Vec<(String, Vec<FormValue>)>,
    marker: ActionMarker,
}

impl FormData {
    pub fn urlencoded(body: &[u8]) -> Self {
        Self::from_fields(pairs(body).map(FormValue::Text))
    }

    fn from_fields(fields: Fields<FormValue>) -> Self {
        Self { fields: fields.entries, marker: fields.marker }
    }

    pub(crate) fn marker(&self) -> &ActionMarker {
        &self.marker
    }

    pub fn multipart(content_type: &str, body: &Bytes) -> Result<Self, FormError> {
        let mut fields = Fields::default();
        for part in crate::multipart::parse(content_type, body)? {
            let value = match part.filename {
                Some(filename) => FormValue::File(File {
                    name: part.name.clone(),
                    filename,
                    content_type: part.content_type.unwrap_or_else(|| "application/octet-stream".into()),
                    bytes: part.data,
                }),
                None => FormValue::Text(String::from_utf8_lossy(&part.data).into_owned()),
            };
            fields.push(part.name, value);
        }
        Ok(Self::from_fields(fields))
    }

    /// Parses a form body by content type; `None` when the body is not a form.
    pub fn from_request(content_type: &str, body: &Bytes) -> Result<Option<Self>, FormError> {
        let essence = content_type.split(';').next().unwrap_or_default().trim();
        if essence.eq_ignore_ascii_case("application/x-www-form-urlencoded") {
            Ok(Some(Self::urlencoded(body)))
        } else if essence.eq_ignore_ascii_case("multipart/form-data") {
            Self::multipart(content_type, body).map(Some)
        } else {
            Ok(None)
        }
    }

    /// All fields in submission order, with repeated keys grouped.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &[FormValue])> {
        self.fields.iter().map(|(key, values)| (key.as_str(), values.as_slice()))
    }

    fn values(&self, name: &str) -> impl Iterator<Item = &FormValue> {
        self.fields.iter().filter(move |(key, _)| key == name).flat_map(|(_, values)| values)
    }

    /// First text value of a field.
    pub fn text(&self, name: &str) -> Option<&str> {
        self.values(name).find_map(|v| match v {
            FormValue::Text(text) => Some(text.as_str()),
            FormValue::File(_) => None,
        })
    }

    /// First file of a field.
    pub fn file(&self, name: &str) -> Option<&File> {
        self.files(name).next()
    }

    /// Every file of a field (`<input type="file" multiple>`).
    pub fn files(&self, name: &str) -> impl Iterator<Item = &File> {
        self.values(name).filter_map(|v| match v {
            FormValue::File(file) => Some(file),
            FormValue::Text(_) => None,
        })
    }

    /// Deserializes the fields into `T` with the lenient form rules.
    pub fn decode<T: DeserializeOwned>(&self) -> Result<T, FormError> {
        let mut left_out = Vec::new();
        loop {
            let error = match T::deserialize(Form { fields: self.fields.clone(), left_out: left_out.clone() }) {
                Ok(value) => return Ok(value),
                Err(error) => error,
            };
            // A field the form lacks could not decode from an empty value (a `String` or a number). Leave it
            // out of the map instead, so `#[serde(default)]` applies; without a default serde reports it missing.
            match error.missing_field() {
                Some(name) if !left_out.contains(&name) && self.values(&name).next().is_none() => left_out.push(name),
                _ => return Err(error),
            }
        }
    }
}

#[cfg(test)]
mod tests;
