// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use crate::parse_body_element;
use crate::parsers::lists::parse_field_list;
use crate::parsers::normalize_name;
use crate::token::{Token, TokenKind as TK};
use crate::token_stream::TokenStream;
use crate::ParserConfig;
use rstu_diagnostics::Diagnostic;
use std::debug_assert_matches;

pub(crate) fn parse_directive(
    stream: &mut TokenStream,
    config: &ParserConfig,
) -> Result<NodeRef, Diagnostic> {
    debug_assert_matches!(stream.kind_at_cursor(), TK::Directive);

    let mut directive = AstNode::new_ref(NodeClass::Directive);
    parse_directive_header(stream, &directive);
    let directive_type = directive.borrow().attributes.get_str("directive_type");

    if stream.kind_at_cursor() == TK::BlankLine {
        directive.push_blank_lines(stream.consume().len())
    }

    // very similar to block parsing, directive can be seen as a special block.
    if stream.kind_at_cursor() == TK::Indent {
        let indent = stream.consume().len();
        directive.with_attr("indent", indent);
        if stream.kind_at_cursor() == TK::Field {
            directive.push_child(parse_field_list(stream, config)?);
        }

        while stream.kind_at_cursor() != TK::Dedent {
            let dir_name = directive_type.as_deref().unwrap_or_default();
            if config.is_rst_directive(dir_name) {
                parse_body_element(stream, &mut directive, config)?;
            } else {
                let raw = AstNode::new_ref(NodeClass::RawContent);
                raw.with_attr("text", stream.consume_indented_text_until(&[TK::EoF]));
                directive.push_child(raw);
            }
        }
        let dedent = stream.consume().len();
        if dedent != indent {
            let width = dedent.abs_diff(indent);
            let rel_indent = if dedent < indent {
                Token::indent(width)
            } else {
                Token::dedent(width)
            };
            stream.insert_at_cursor(rel_indent);
        }
    }
    Ok(directive)
}

fn parse_directive_header(stream: &mut TokenStream, directive: &NodeRef) {
    let directive_marker = stream.consume().lexeme;
    let marker_content = directive_marker
        .strip_prefix(".. ")
        .and_then(|marker| marker.strip_suffix("::"))
        .unwrap_or_default();
    let marker_parts: Vec<_> = marker_content
        .split('|')
        .filter(|part| !part.is_empty())
        .collect();

    if marker_parts.len() >= 2 {
        let label_raw = marker_parts[0];
        let label = normalize_name(label_raw);
        if label != label_raw {
            directive.with_attr("label_raw", label_raw);
        }
        directive.with_attr("label", label);
    }
    directive.with_attr(
        "directive_type",
        marker_parts.last().copied().unwrap_or_default().trim(),
    );

    let mut directive_arguments = String::new();
    while !matches!(stream.kind_at_cursor(), TK::NewLine | TK::EoF) {
        directive_arguments.push_str(&stream.consume().lexeme);
    }
    let directive_arguments = directive_arguments.trim();
    if !directive_arguments.is_empty() {
        directive.with_attr("directive_arguments", directive_arguments);
    }
    stream.consume_newline();
}

#[cfg(test)]
mod tests {
    use super::parse_directive;
    use crate::lexer::tokenize;
    use crate::{Diagnostics, ParserConfig};

    #[test]
    fn parse_substitution_directive_marker() {
        let mut stream = tokenize(
            ".. |name\\ with  spaces| custom:directive:: target\n",
            &ParserConfig::default(),
            &mut Diagnostics::default(),
        );
        stream.consume(); //synthetic blank line

        let directive = parse_directive(&mut stream, &ParserConfig::default()).unwrap();
        let directive = directive.borrow();

        assert_eq!(
            directive.attributes.get_str("label").as_deref(),
            Some("name with spaces")
        );
        assert_eq!(
            directive.attributes.get_str("label_raw").as_deref(),
            Some(r"name\ with  spaces")
        );
        assert_eq!(
            directive.attributes.get_str("directive_type").as_deref(),
            Some("custom:directive")
        );
        assert_eq!(
            directive
                .attributes
                .get_str("directive_arguments")
                .as_deref(),
            Some("target")
        );
    }
}
