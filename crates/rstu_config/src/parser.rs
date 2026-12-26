// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use std::collections::BTreeMap;

use serde::Deserialize;

const MIN_INDENT: usize = 1;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DirectiveContentType {
    #[default]
    Raw,
    Rst,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldUnit {
    #[default]
    Raw,
    Rst,
    Number,
    Pixel,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectiveTypeDef {
    pub name: String,
    pub content_type: DirectiveContentType,
    pub field_units: BTreeMap<String, FieldUnit>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DefaultDirective {
    name: String,
    content_type: DirectiveContentType,
    #[serde(default)]
    fields: Vec<BTreeMap<String, FieldUnit>>,
}

fn default_directive_types() -> Vec<DirectiveTypeDef> {
    deserialize_directive_types(include_str!("default_directives.yaml"))
}

pub fn deserialize_directive_types(yaml: &str) -> Vec<DirectiveTypeDef> {
    let defaults: Vec<DefaultDirective> =
        serde_saphyr::from_str(yaml).expect("invalid embedded default directives YAML");
    defaults
        .into_iter()
        .map(|default| {
            let mut field_units = BTreeMap::new();
            for (name, unit) in default.fields.into_iter().flatten() {
                assert!(
                    field_units.insert(name.clone(), unit).is_none(),
                    "duplicate field {name:?} in default directive {:?}",
                    default.name
                );
            }
            DirectiveTypeDef {
                name: default.name,
                content_type: default.content_type,
                field_units,
            }
        })
        .collect()
}

/// Configuration for parsing and diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParserConfig {
    pub directive_def: Vec<DirectiveTypeDef>,
    pub min_indent: usize,
    pub free_field_units: BTreeMap<String, FieldUnit>,
}

impl Default for ParserConfig {
    fn default() -> Self {
        Self {
            directive_def: default_directive_types(),
            min_indent: MIN_INDENT,
            free_field_units: BTreeMap::new(),
        }
    }
}

impl ParserConfig {
    pub fn directive_content_mode(&self, name: &str) -> DirectiveContentType {
        self.directive_def
            .iter()
            .find(|candidate| candidate.name == name)
            .map(|directive| directive.content_type)
            .unwrap_or(DirectiveContentType::Raw)
    }

    pub fn field_value_mode(&self, directive: Option<&str>, field_name: &str) -> FieldUnit {
        if let Some(directive_name) = directive {
            let mode = self
                .directive_def
                .iter()
                .find(|directive| directive.name == directive_name);
            if let Some(directive_mode) = mode {
                directive_mode
                    .field_units
                    .get(field_name)
                    .unwrap_or(&FieldUnit::Raw)
                    .to_owned()
            } else {
                FieldUnit::Rst
            }
        } else {
            self.free_field_units
                .get(field_name)
                .unwrap_or(&FieldUnit::Raw)
                .to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_directives_and_fields_come_from_yaml() {
        let config = ParserConfig::default();
        for name in ["figure", "note", "image"] {
            assert_eq!(
                config.directive_content_mode(name),
                DirectiveContentType::Rst,
                "{name}"
            );
        }
        assert_eq!(
            config.directive_content_mode("unknown"),
            DirectiveContentType::Raw
        );
        assert_eq!(
            config.directive_content_mode("role"),
            DirectiveContentType::Raw
        );
        assert_eq!(
            config.field_value_mode(Some("image"), "height"),
            FieldUnit::Rst
        );
        assert_eq!(
            config.field_value_mode(Some("image"), "width"),
            FieldUnit::Rst
        );
        assert_eq!(
            config.field_value_mode(Some("unknown"), "height"),
            FieldUnit::Rst
        );
        assert_eq!(config.field_value_mode(None, "height"), FieldUnit::Raw);
    }

    #[test]
    fn yaml_supports_all_content_and_field_modes() {
        let yaml = r#"
- name: example
  content_type: raw
  fields:
  - raw: raw
  - rst: rst
  - number: number
  - pixel: pixel
"#;
        let directives = deserialize_directive_types(yaml);
        assert_eq!(directives[0].content_type, DirectiveContentType::Raw);
        let fields = &directives[0].field_units;
        assert_eq!(fields["raw"], FieldUnit::Raw);
        assert_eq!(fields["rst"], FieldUnit::Rst);
        assert_eq!(fields["number"], FieldUnit::Number);
        assert_eq!(fields["pixel"], FieldUnit::Pixel);
    }

    #[test]
    #[should_panic(expected = "duplicate field \"height\"")]
    fn duplicate_default_fields_are_rejected() {
        deserialize_directive_types(
            "- name: image\n  content_type: rst\n  fields:\n  - height: rst\n  - height: raw\n",
        );
    }
}
