//! JSON 的安全校验及显式格式化。

use super::limit;
use crate::model::{AppError, Result};
use serde::Deserialize;
use serde::de::{DeserializeSeed, Deserializer, Error as _, MapAccess, SeqAccess, Visitor};
use std::collections::HashSet;
use std::fmt;

// serde_json::Value 会覆盖重复键，因此在构造 Value 前遍历原始流。
struct Unique;
impl<'de> DeserializeSeed<'de> for Unique {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> std::result::Result<(), D::Error> {
        d.deserialize_any(UniqueVisitor)
    }
}
struct UniqueVisitor;
impl<'de> Visitor<'de> for UniqueVisitor {
    type Value = ();
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("无重复键的 JSON")
    }
    fn visit_bool<E: serde::de::Error>(self, _: bool) -> std::result::Result<(), E> {
        Ok(())
    }
    fn visit_i64<E: serde::de::Error>(self, _: i64) -> std::result::Result<(), E> {
        Ok(())
    }
    fn visit_u64<E: serde::de::Error>(self, _: u64) -> std::result::Result<(), E> {
        Ok(())
    }
    fn visit_f64<E: serde::de::Error>(self, _: f64) -> std::result::Result<(), E> {
        Ok(())
    }
    fn visit_str<E: serde::de::Error>(self, _: &str) -> std::result::Result<(), E> {
        Ok(())
    }
    fn visit_string<E: serde::de::Error>(self, _: String) -> std::result::Result<(), E> {
        Ok(())
    }
    fn visit_unit<E: serde::de::Error>(self) -> std::result::Result<(), E> {
        Ok(())
    }
    fn visit_none<E: serde::de::Error>(self) -> std::result::Result<(), E> {
        Ok(())
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> std::result::Result<(), A::Error> {
        while seq.next_element_seed(Unique)?.is_some() {}
        Ok(())
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> std::result::Result<(), A::Error> {
        let mut keys = HashSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if !keys.insert(key) {
                return Err(A::Error::custom("JSON 对象包含重复键"));
            }
            map.next_value_seed(Unique)?;
        }
        Ok(())
    }
}

/// 校验 JSON 语法；重复键在查看时保留。
pub fn validate_json(input: &str) -> Result<()> {
    let mut de = serde_json::Deserializer::from_str(input);
    serde::de::IgnoredAny::deserialize(&mut de).map_err(|e| AppError::invalid(e.to_string()))?;
    de.end().map_err(|e| AppError::invalid(e.to_string()))
}

pub(super) fn validate_unique_json(input: &str) -> Result<()> {
    let mut de = serde_json::Deserializer::from_str(input);
    Unique
        .deserialize(&mut de)
        .map_err(|e| AppError::invalid(e.to_string()))?;
    de.end().map_err(|e| AppError::invalid(e.to_string()))
}

/// 返回格式化后的新文本；绝不修改传入值或丢弃重复键。
pub fn format_json(input: &str, max_bytes: usize) -> Result<String> {
    validate_unique_json(input)?;
    let value: serde_json::Value = serde_json::from_str(input)?;
    let mut writer = super::media::BoundedWriter::new(max_bytes);
    serde_json::to_writer_pretty(&mut writer, &value).map_err(|e| {
        if writer.exceeded() {
            limit()
        } else {
            AppError::invalid(e.to_string())
        }
    })?;
    String::from_utf8(writer.into_inner()).map_err(|e| AppError::invalid(e.to_string()))
}
