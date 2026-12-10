// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

const DEFAULT_RST_DIRECTIVES: &[&str] = &["figure", "note", "image"];
const INDENT_GRACE: usize = 1;

fn default_rst_directives() -> Vec<String> {
    DEFAULT_RST_DIRECTIVES
        .iter()
        .map(|name| name.to_string())
        .collect()
}

/// Configuration for the few places where parsing depends on user settings (currently directives only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParserConfig {
    /// Names of directives whose body is parsed as rst.
    pub rst_directives: Vec<String>,
    pub indent_grace: usize,
}

impl Default for ParserConfig {
    fn default() -> Self {
        Self {
            rst_directives: default_rst_directives(),
            indent_grace: INDENT_GRACE,
        }
    }
}

impl ParserConfig {
    /// Check if a directive name should have its body parsed as RST.
    pub fn is_rst_directive(&self, name: &str) -> bool {
        self.rst_directives
            .iter()
            .any(|candidate| candidate == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_includes_figure_note_image() {
        let config = ParserConfig::default();
        assert!(config.is_rst_directive("figure"));
        assert!(config.is_rst_directive("note"));
        assert!(config.is_rst_directive("image"));
    }

    #[test]
    fn custom_config_uses_provided_directives() {
        let config = ParserConfig {
            rst_directives: vec!["custom".to_string(), "directive".to_string()],
            indent_grace: 5,
        };
        assert!(config.is_rst_directive("custom"));
        assert!(config.is_rst_directive("directive"));
        assert!(!config.is_rst_directive("figure"));
        assert_eq!(config.indent_grace, 5);
    }

    #[test]
    fn is_rst_directive_returns_false_for_unknown_directive() {
        let config = ParserConfig::default();
        assert!(!config.is_rst_directive("unknown"));
    }
}
