// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use super::{consume_trailing_blank_lines, parse_item_body};
use crate::parsers::with_hanging_indent;
use crate::units;
use crate::{FieldUnit, ParserConfig};
use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_diagnostics::Diagnostic;
use rstu_lexer::token::TokenKind as TK;
use rstu_lexer::token_stream::TokenStream;
use std::debug_assert_matches;
pub(crate) fn parse_field_list(
    stream: &mut TokenStream,
    config: &ParserConfig,
    directive: Option<&str>,
) -> Result<NodeRef, Diagnostic> {
    debug_assert_matches!(stream.kind_at_cursor(), TK::Field);

    let list = AstNode::new_ref(NodeClass::FieldList);

    while stream.kind_at_cursor() == TK::Field {
        let item = AstNode::new_ref(NodeClass::FieldListItem);
        let field_token = stream.consume();
        let field_name = field_token
            .lexeme
            .strip_prefix(':')
            .and_then(|name| name.strip_suffix(':'))
            .unwrap()
            .to_owned();
        item.with_attr("fieldname", field_name.clone());

        let dedent_len = field_token.len();
        let field_value = match config.field_value_mode(directive, &field_name) {
            FieldUnit::Raw => with_hanging_indent(stream, raw_item)?,
            FieldUnit::Rst => parse_item_body(stream, dedent_len, config)?,
            FieldUnit::Pixel => units::parse_number_pixel(stream)?,
            FieldUnit::Number => units::parse_number(stream)?,
        };

        item.push_child(field_value);
        list.push_child(item);
        consume_trailing_blank_lines(stream, &list);
    }

    Ok(list)
}

fn raw_item(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    let raw = AstNode::new_ref(NodeClass::RawContent);
    Ok(raw.with_attr("text", stream.consume_indented_text_until(&[TK::EoF])))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::parse_field_list;
    use crate::ParserConfig;
    use rstu_ast::{NodeClass, NodeRef};
    use rstu_config::parser::{DirectiveContentType, DirectiveTypeDef};
    use rstu_diagnostics::Code;
    use rstu_lexer::tokenize;

    #[test]
    fn default_image_height_parses_rst_but_unknown_field_is_raw() {
        fn contains_class(node: &NodeRef, class: NodeClass) -> bool {
            let node = node.borrow();
            node.class == class
                || node
                    .children
                    .iter()
                    .any(|child| contains_class(child, class))
        }

        let mut stream = tokenize(":height: *tall*\n:custom: *wide*\n");
        stream.consume();
        let list = parse_field_list(&mut stream, &ParserConfig::default(), Some("image")).unwrap();
        let list = list.borrow();
        assert!(contains_class(&list.children[0], NodeClass::Emphasis));
        assert!(!contains_class(&list.children[0], NodeClass::RawContent));
        assert!(contains_class(&list.children[1], NodeClass::RawContent));
        assert!(!contains_class(&list.children[1], NodeClass::Emphasis));
    }

    #[test]
    fn parses_directive_number_with_unit() {
        let mut config = ParserConfig::default();
        config.directive_def.push(DirectiveTypeDef {
            name: "custom-image".to_string(),
            content_type: DirectiveContentType::Raw,
            field_units: {
                let mut b = BTreeMap::new();
                b.insert("height".to_string(), crate::FieldUnit::Pixel);
                b
            },
        });
        let mut stream = tokenize(":height: 20px\n:height: 30 px\n");
        stream.consume();

        let list = parse_field_list(&mut stream, &config, Some("custom-image")).unwrap();
        assert_eq!(list.borrow().children.len(), 2);
        let item = list.borrow().children[0].clone();
        let item = item.borrow();
        assert_eq!(
            item.attributes.get_str("fieldname").as_deref(),
            Some("height")
        );
        let value = item.children[0].borrow();
        assert_eq!(value.class, NodeClass::Value);
        assert_eq!(value.attributes.get_str("unit").as_deref(), Some("px"));
        assert_eq!(value.attributes.get_str("value").as_deref(), Some("20"));
    }

    #[test]
    fn context_free_number_rule_is_used_as_fallback() {
        let mut config = ParserConfig::default();
        config.directive_def.push(DirectiveTypeDef {
            name: "custom-image".to_string(),
            content_type: DirectiveContentType::Raw,
            field_units: {
                let mut b = BTreeMap::new();
                b.insert("scale".to_string(), crate::FieldUnit::Number);
                b
            },
        });
        let mut stream = tokenize(":scale: 75\n");
        stream.consume();

        let list = parse_field_list(&mut stream, &config, Some("custom-image")).unwrap();
        let item = list.borrow().children[0].clone();
        let item = item.borrow();
        let value = item.children[0].borrow();
        assert_eq!(value.class, NodeClass::Value);
        assert_eq!(value.attributes.get_str("value").as_deref(), Some("75"));
    }

    #[test]
    fn invalid_numeric_field_returns_a_diagnostic() {
        let mut config = ParserConfig::default();
        config
            .free_field_units
            .insert("width".to_string(), crate::FieldUnit::Pixel);
        config
            .free_field_units
            .insert("scale".to_string(), crate::FieldUnit::Number);
        for (input, expected) in [
            (":width: 20mm\n", Code::InvalidPixel),
            (":scale: invalid\n", Code::InvalidNumber),
        ] {
            let mut stream = tokenize(input);
            stream.consume();
            let error = parse_field_list(&mut stream, &config, None).unwrap_err();
            assert_eq!(error.code, expected);
        }
    }

    #[test]
    fn explicit_raw_rule_preserves_inline_markup_as_text() {
        let mut config = ParserConfig::default();
        config.directive_def.push(DirectiveTypeDef {
            name: "image".to_string(),
            content_type: DirectiveContentType::Raw,
            field_units: {
                let mut b = BTreeMap::new();
                b.insert("template".to_string(), crate::FieldUnit::Raw);
                b
            },
        });
        let mut stream = tokenize(":template: *raw text*\n");
        stream.consume();

        let list = parse_field_list(&mut stream, &config, None).unwrap();
        let item = list.borrow().children[0].clone();
        let item = item.borrow();
        let raw = item.children[0].borrow();
        assert_eq!(raw.class, NodeClass::RawContent);
        assert_eq!(
            raw.attributes.get_str("text").as_deref(),
            Some("*raw text*")
        );
    }

    #[test]
    fn explicit_raw_rule_preserves_multiline_field_body() {
        let mut config = ParserConfig::default();
        config.directive_def.push(DirectiveTypeDef {
            name: "image".to_string(),
            content_type: DirectiveContentType::Raw,
            field_units: {
                let mut b = BTreeMap::new();
                b.insert("template".to_string(), crate::FieldUnit::Raw);
                b
            },
        });
        let mut stream = tokenize(":template: *first*\n  second\n:next: value\n");
        stream.consume();

        let list = parse_field_list(&mut stream, &config, None).unwrap();
        let item = list.borrow().children[0].clone();
        let item = item.borrow();
        assert_eq!(
            item.children[0]
                .borrow()
                .attributes
                .get_str("text")
                .as_deref(),
            Some("*first*\n  second")
        );
        assert_eq!(list.borrow().children.len(), 2);
        assert_eq!(
            list.borrow().children[1]
                .borrow()
                .attributes
                .get_str("fieldname")
                .as_deref(),
            Some("next")
        );
    }
}
