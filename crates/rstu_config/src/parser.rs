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
pub enum FieldMode {
    #[default]
    Raw,
    Rst,
    Value,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectiveTypeDef {
    pub name: String,
    pub content_type: DirectiveContentType,
    pub field_modes: BTreeMap<String, FieldMode>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DefaultDirective {
    name: String,
    content_type: DirectiveContentType,
    #[serde(default)]
    fields: Vec<BTreeMap<String, FieldMode>>,
}

fn default_directive_types() -> BTreeMap<String, DirectiveTypeDef> {
    deserialize_directive_types(include_str!("default_directives.yaml"))
}

pub fn deserialize_directive_types(yaml: &str) -> BTreeMap<String, DirectiveTypeDef> {
    let defaults: Vec<DefaultDirective> =
        serde_saphyr::from_str(yaml).expect("invalid embedded default directives YAML");
    let mut directives = BTreeMap::new();
    for default in defaults {
        let mut field_modes = BTreeMap::new();
        for (name, mode) in default.fields.into_iter().flatten() {
            assert!(
                field_modes.insert(name.clone(), mode).is_none(),
                "duplicate field {name:?} in default directive {:?}",
                default.name
            );
        }
        let directive = DirectiveTypeDef {
            name: default.name,
            content_type: default.content_type,
            field_modes,
        };
        directives
            .entry(directive.name.clone())
            .or_insert(directive);
    }
    directives
}

/// Configuration for parsing and diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParserConfig {
    pub directive_def: BTreeMap<String, DirectiveTypeDef>,
    pub min_indent: usize,
    pub free_field_modes: BTreeMap<String, FieldMode>,
}

impl Default for ParserConfig {
    fn default() -> Self {
        Self {
            directive_def: default_directive_types(),
            min_indent: MIN_INDENT,
            free_field_modes: BTreeMap::new(),
        }
    }
}

impl ParserConfig {
    pub fn directive_content_mode(&self, name: &str) -> DirectiveContentType {
        self.directive_def
            .get(name)
            .map(|directive| directive.content_type)
            .unwrap_or(DirectiveContentType::Raw)
    }

    pub fn field_value_mode(&self, directive: Option<&str>, field_name: &str) -> FieldMode {
        if let Some(directive_name) = directive {
            self.directive_def
                .get(directive_name)
                .and_then(|directive| directive.field_modes.get(field_name))
                .copied()
                .unwrap_or(FieldMode::Raw)
        } else {
            self.free_field_modes
                .get(field_name)
                .copied()
                .unwrap_or(FieldMode::Rst)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("figure")]
    #[case("note")]
    #[case("image")]
    fn default_directives_and_fields_come_from_yaml(#[case] name: &str) {
        let config = ParserConfig::default();
        assert_eq!(
            config.directive_content_mode(name),
            DirectiveContentType::Rst,
            "{name}"
        );
    }

    #[test]
    fn default_directive_and_field_modes_are_correct() {
        let config = ParserConfig::default();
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
            FieldMode::Value
        );
        assert_eq!(
            config.field_value_mode(Some("image"), "width"),
            FieldMode::Value
        );
        assert_eq!(
            config.field_value_mode(Some("unknown"), "height"),
            FieldMode::Raw
        );
        assert_eq!(
            config.field_value_mode(Some("image"), "unknown"),
            FieldMode::Raw
        );
        assert_eq!(config.field_value_mode(None, "height"), FieldMode::Rst);
    }

    #[test]
    fn yaml_supports_all_content_and_field_modes() {
        let yaml = r#"
- name: example
  content_type: raw
  fields:
  - raw: raw
  - rst: rst
  - value: value
"#;
        let directives = deserialize_directive_types(yaml);
        assert_eq!(
            directives["example"].content_type,
            DirectiveContentType::Raw
        );
        let fields = &directives["example"].field_modes;
        assert_eq!(fields["raw"], FieldMode::Raw);
        assert_eq!(fields["rst"], FieldMode::Rst);
        assert_eq!(fields["value"], FieldMode::Value);
    }

    #[test]
    fn free_fields_can_override_the_rst_default() {
        let mut config = ParserConfig::default();
        config.free_field_modes.insert("raw".into(), FieldMode::Raw);
        config
            .free_field_modes
            .insert("value".into(), FieldMode::Value);
        assert_eq!(config.field_value_mode(None, "raw"), FieldMode::Raw);
        assert_eq!(config.field_value_mode(None, "value"), FieldMode::Value);
        assert_eq!(config.field_value_mode(None, "other"), FieldMode::Rst);
        assert_eq!(
            config.field_value_mode(Some("unknown"), "value"),
            FieldMode::Raw
        );
    }

    #[test]
    fn old_unit_specific_modes_are_rejected() {
        for mode in ["number", "pixel"] {
            assert!(serde_saphyr::from_str::<FieldMode>(mode).is_err());
        }
    }

    #[test]
    #[should_panic(expected = "duplicate field \"height\"")]
    fn duplicate_default_fields_are_rejected() {
        deserialize_directive_types(
            "- name: image\n  content_type: rst\n  fields:\n  - height: rst\n  - height: raw\n",
        );
    }
}
