// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use serde_json::Value;
use std::collections::BTreeMap;
use std::ops::Index;

#[derive(Debug, Clone, PartialEq)]
pub enum AttributeType {
    Integer(i32),
    I64(i64),
    U64(u64),
    Float(f64),
    String(String),
    Usize(usize),
}

impl AttributeType {
    pub fn as_str(&self) -> Option<String> {
        match self {
            AttributeType::Integer(value) => Some(value.to_string()),
            AttributeType::I64(value) => Some(value.to_string()),
            AttributeType::U64(value) => Some(value.to_string()),
            AttributeType::Float(value) => Some(value.to_string()),
            AttributeType::String(value) => Some(value.clone()),
            AttributeType::Usize(value) => Some(value.to_string()),
        }
    }

    pub(crate) fn to_json_value(&self) -> Value {
        match self {
            AttributeType::Integer(value) => Value::from(*value),
            AttributeType::I64(value) => Value::from(*value),
            AttributeType::U64(value) => Value::from(*value),
            AttributeType::Float(value) => Value::from(*value),
            AttributeType::String(value) => Value::String(value.clone()),
            AttributeType::Usize(value) => Value::from(*value as u64),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Attributes(BTreeMap<String, AttributeType>);

impl Attributes {
    pub fn insert(
        &mut self,
        key: impl Into<String>,
        value: impl Into<AttributeType>,
    ) -> Option<AttributeType> {
        self.0.insert(key.into(), value.into())
    }

    pub fn get(&self, key: &str) -> Option<&AttributeType> {
        self.0.get(key)
    }

    pub fn remove(&mut self, key: &str) -> Option<AttributeType> {
        self.0.remove(key)
    }

    pub fn get_usize(&self, key: &str) -> Option<usize> {
        match self.get(key)? {
            AttributeType::Usize(value) => Some(*value),
            _ => None,
        }
    }

    pub fn get_str(&self, key: &str) -> Option<String> {
        self.get(key).and_then(AttributeType::as_str)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl<'a> IntoIterator for &'a Attributes {
    type Item = (&'a String, &'a AttributeType);
    type IntoIter = std::collections::btree_map::Iter<'a, String, AttributeType>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl Index<&str> for Attributes {
    type Output = AttributeType;

    fn index(&self, key: &str) -> &Self::Output {
        &self.0[key]
    }
}

impl From<String> for AttributeType {
    fn from(value: String) -> Self {
        AttributeType::String(value)
    }
}

impl From<&str> for AttributeType {
    fn from(value: &str) -> Self {
        AttributeType::String(value.to_owned())
    }
}

macro_rules! impl_from_signed {
    ($($type:ty),* $(,)?) => {
        $(
            impl From<$type> for AttributeType {
                fn from(value: $type) -> Self {
                    AttributeType::Integer(value as i32)
                }
            }
        )*
    };
}

macro_rules! impl_from_unsigned {
    ($($type:ty),* $(,)?) => {
        $(
            impl From<$type> for AttributeType {
                fn from(value: $type) -> Self {
                    AttributeType::Usize(value as usize)
                }
            }
        )*
    };
}

impl_from_signed!(i8, i16, i32);
impl_from_unsigned!(u8, u16, u32, usize);

impl From<i64> for AttributeType {
    fn from(value: i64) -> Self {
        AttributeType::I64(value)
    }
}

impl From<isize> for AttributeType {
    fn from(value: isize) -> Self {
        AttributeType::I64(value as i64)
    }
}

impl From<u64> for AttributeType {
    fn from(value: u64) -> Self {
        AttributeType::U64(value)
    }
}

impl From<f32> for AttributeType {
    fn from(value: f32) -> Self {
        AttributeType::Float(value as f64)
    }
}

impl From<f64> for AttributeType {
    fn from(value: f64) -> Self {
        AttributeType::Float(value)
    }
}

impl From<bool> for AttributeType {
    fn from(value: bool) -> Self {
        AttributeType::String(value.to_string())
    }
}
