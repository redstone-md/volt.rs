//! serde deserializers over form fields: `FormData::decode` and `from_bytes` turn fields into any `Deserialize` type.

use serde::de::{self, DeserializeSeed, IntoDeserializer, MapAccess, SeqAccess, Visitor};
use serde::forward_to_deserialize_any;

use super::{FormError, FormValue};
use crate::file::{self, File};

/// Form fields to deserialize. Struct fields missing from the form are added as empty values, so unchecked
/// checkboxes read as `false` and absent lists as empty, except those in `left_out`.
pub(super) struct Form {
    pub(super) fields: Vec<(String, Vec<FormValue>)>,
    pub(super) left_out: Vec<String>,
}

impl<'de> de::Deserializer<'de> for Form {
    type Error = FormError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_map(FieldAccess { fields: self.fields.into_iter(), value: None })
    }

    fn deserialize_struct<V: Visitor<'de>>(
        mut self,
        _name: &'static str,
        names: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, FormError> {
        for name in names {
            if !self.fields.iter().any(|(k, _)| k == name) && !self.left_out.iter().any(|k| k == name) {
                self.fields.push(((*name).to_owned(), Vec::new()));
            }
        }
        self.deserialize_any(visitor)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit
        unit_struct newtype_struct seq tuple tuple_struct map enum identifier ignored_any
    }
}

struct FieldAccess {
    fields: std::vec::IntoIter<(String, Vec<FormValue>)>,
    value: Option<(String, Vec<FormValue>)>,
}

impl<'de> MapAccess<'de> for FieldAccess {
    type Error = FormError;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, FormError> {
        match self.fields.next() {
            Some((key, values)) => {
                let out = seed.deserialize(key.clone().into_deserializer()).map(Some);
                self.value = Some((key, values));
                out
            }
            None => Ok(None),
        }
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, FormError> {
        let (key, values) = self.value.take().ok_or_else(|| FormError("value without key".into()))?;
        seed.deserialize(Values { key, values })
    }
}

struct Values {
    key: String,
    values: Vec<FormValue>,
}

impl Values {
    fn first(&self) -> Result<&str, FormError> {
        match self.values.first() {
            Some(FormValue::Text(text)) => Ok(text),
            Some(FormValue::File(_)) => Err(FormError(format!("expected text for `{}`, got a file", self.key))),
            None => Err(FormError(format!("missing field `{}`", self.key))),
        }
    }

    fn parse<T: std::str::FromStr>(&self) -> Result<T, FormError> {
        let raw = self.first()?.trim();
        raw.parse().map_err(|_| FormError(format!("invalid value for `{}`: {raw:?}", self.key)))
    }

    /// A single JSON object text value: how the client sends nested objects next to files.
    fn json(&self) -> Result<Option<serde_json::Value>, FormError> {
        match self.values.as_slice() {
            [FormValue::Text(text)] if text.trim_start().starts_with('{') => serde_json::from_str(text)
                .map(Some)
                .map_err(|e| FormError(format!("invalid JSON for `{}`: {e}", self.key))),
            _ => Ok(None),
        }
    }

    /// Takes the single file value, or gives the values back untouched.
    fn into_file(mut self) -> Result<File, Self> {
        match self.values.as_slice() {
            [FormValue::File(_)] => match self.values.pop() {
                Some(FormValue::File(file)) => Ok(file),
                _ => Err(self),
            },
            _ => Err(self),
        }
    }
}

macro_rules! parse_number {
    ($($method:ident => $visit:ident),+) => {
        $(fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
            visitor.$visit(self.parse()?)
        })+
    };
}

impl<'de> de::Deserializer<'de> for Values {
    type Error = FormError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        if self.values.len() != 1 {
            return self.deserialize_seq(visitor);
        }
        match self.into_file() {
            Ok(file) => visitor.visit_map(FileAccess { file, field: 0 }),
            Err(values) => visitor.visit_string(values.first()?.to_owned()),
        }
    }

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        let value = match self.values.first() {
            None => None,
            Some(_) => Some(self.first()?.to_ascii_lowercase()),
        };
        let truthy = match value.as_deref() {
            None | Some("" | "false" | "off" | "0" | "no") => false,
            Some("true" | "on" | "1" | "yes") => true,
            Some(other) => {
                return Err(FormError(format!("invalid boolean for `{}`: {other:?}", self.key)));
            }
        };
        visitor.visit_bool(truthy)
    }

    parse_number! {
        deserialize_i8 => visit_i8, deserialize_i16 => visit_i16, deserialize_i32 => visit_i32,
        deserialize_i64 => visit_i64, deserialize_i128 => visit_i128, deserialize_u8 => visit_u8,
        deserialize_u16 => visit_u16, deserialize_u32 => visit_u32, deserialize_u64 => visit_u64,
        deserialize_u128 => visit_u128, deserialize_f32 => visit_f32, deserialize_f64 => visit_f64,
        deserialize_char => visit_char
    }

    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_string(self.first()?.to_owned())
    }

    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        self.deserialize_str(visitor)
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        match self.values.first() {
            None => visitor.visit_none(),
            Some(FormValue::Text(text)) if text.is_empty() => visitor.visit_none(),
            _ => visitor.visit_some(self),
        }
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_seq(Items { key: self.key, values: self.values.into_iter() })
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, FormError> {
        let key = self.key.clone();
        match self.into_file() {
            Ok(file) => visitor.visit_map(FileAccess { file, field: 0 }),
            Err(values) if values.values.is_empty() => Err(FormError(format!("missing field `{key}`"))),
            Err(_) if name == "File" => Err(FormError(format!("expected a file for `{key}`"))),
            Err(values) => match values.json()? {
                Some(json) => json.deserialize_struct(name, fields, visitor).map_err(de::Error::custom),
                None => values.deserialize_any(visitor),
            },
        }
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        match self.json()? {
            Some(json) => json.deserialize_map(visitor).map_err(de::Error::custom),
            None => self.deserialize_any(visitor),
        }
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_unit()
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(self, _: &'static str, visitor: V) -> Result<V::Value, FormError> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, FormError> {
        if let Some(json) = self.json()? {
            return json.deserialize_enum(name, variants, visitor).map_err(de::Error::custom);
        }
        let value: de::value::StringDeserializer<FormError> = self.first()?.to_owned().into_deserializer();
        visitor.visit_enum(value)
    }

    forward_to_deserialize_any! {
        bytes byte_buf unit_struct tuple tuple_struct identifier ignored_any
    }
}

/// Presents a [`File`] as a map with the keys of [`file::FIELDS`].
struct FileAccess {
    file: File,
    field: usize,
}

impl<'de> MapAccess<'de> for FileAccess {
    type Error = FormError;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, FormError> {
        match file::FIELDS.get(self.field) {
            Some(key) => seed.deserialize((*key).into_deserializer()).map(Some),
            None => Ok(None),
        }
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, FormError> {
        self.field += 1;
        match self.field {
            1 => seed.deserialize(std::mem::take(&mut self.file.name).into_deserializer()),
            2 => seed.deserialize(std::mem::take(&mut self.file.filename).into_deserializer()),
            3 => seed.deserialize(std::mem::take(&mut self.file.content_type).into_deserializer()),
            _ => seed.deserialize(de::value::BytesDeserializer::new(&self.file.bytes)),
        }
    }
}

struct Items {
    key: String,
    values: std::vec::IntoIter<FormValue>,
}

impl<'de> SeqAccess<'de> for Items {
    type Error = FormError;

    fn next_element_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, FormError> {
        match self.values.next() {
            Some(value) => seed.deserialize(Values { key: self.key.clone(), values: vec![value] }).map(Some),
            None => Ok(None),
        }
    }
}
