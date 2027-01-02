// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_config::parser::DirectiveContentType;

use crate::parse_body_element;
use crate::parsers::finish_indented_block;
use crate::parsers::lists::parse_field_list;
use crate::parsers::normalize_name;
use crate::ParserConfig;
use regex::Regex;
use rstu_diagnostics::Diagnostic;
use rstu_lexer::token::TokenKind as TK;
use rstu_lexer::token_stream::TokenStream;
use std::debug_assert_matches;
use std::sync::LazyLock;

static DIRECTIVE_MARKER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\.\.\s(?:\|(?P<label>[^|]+)\|\s+)?(?P<directive_type>\S+)::$").unwrap()
});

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
            directive.push_child(parse_field_list(stream, config, directive_type.as_deref())?);
        }

        while stream.kind_at_cursor() != TK::Dedent {
            let dir_name = directive_type.as_deref().unwrap_or_default();
            if config.directive_content_mode(dir_name) == DirectiveContentType::Rst {
                parse_body_element(stream, &mut directive, config)?;
            } else {
                let raw = AstNode::new_ref(NodeClass::RawContent);
                raw.with_attr("text", stream.consume_indented_text_until(&[TK::EoF]));
                directive.push_child(raw);
            }
        }
        finish_indented_block(stream, indent);
    }
    Ok(directive)
}

fn parse_directive_header(stream: &mut TokenStream, directive: &NodeRef) {
    let directive_marker = stream.consume().lexeme;
    let captures = DIRECTIVE_MARKER
        .captures(&directive_marker)
        .expect("directive token must match the directive marker pattern");
    let label = captures.name("label");
    if let Some(label) = label {
        let label_raw = label.as_str();
        let label = normalize_name(label_raw);
        if label != label_raw {
            directive.with_attr("label_raw", label_raw);
        }
        directive.with_attr("label", label);
    }
    directive
        .with_attr("marker", directive_marker.as_str())
        .with_attr(
            "directive_type",
            captures.name("directive_type").unwrap().as_str(),
        );

    let mut directive_arguments = String::new();
    while !matches!(stream.kind_at_cursor(), TK::NewLine | TK::EoF) {
        directive_arguments.push_str(&stream.consume().lexeme);
    }
    let directive_arguments = directive_arguments.trim().to_string();
    stream.consume_newline();

    let directive_arguments = if label.is_some()
        && directive_arguments.is_empty()
        && stream.kind_at_cursor() == TK::Indent
    {
        stream.consume();
        let continuation = stream
            .consume_text_until(&[TK::NewLine, TK::EoF])
            .trim()
            .to_string();
        if stream.kind_at_cursor() == TK::NewLine {
            stream.consume_newline();
        }
        continuation
    } else {
        directive_arguments
    };
    if !directive_arguments.is_empty() {
        directive.with_attr("directive_arguments", directive_arguments);
    }
}

#[cfg(test)]
mod tests {
    use super::parse_directive;
    use crate::ParserConfig;
    use rstu_lexer::token::TokenKind as TK;
    use rstu_lexer::tokenize;

    /// GIVEN a directive with an argument
    /// WHEN its header is parsed
    /// THEN its marker, type, and argument are stored
    #[test]
    fn parse_directive_marker() {
        let normalized = crate::preprocess::normalize_source(".. image:: picture.png\n");
        let mut stream = tokenize(normalized);
        stream.consume();

        let directive = parse_directive(&mut stream, &ParserConfig::default()).unwrap();
        let directive = directive.borrow();

        assert_eq!(
            directive.attributes.get_str("marker").as_deref(),
            Some(".. image::")
        );
        assert_eq!(
            directive.attributes.get_str("directive_type").as_deref(),
            Some("image")
        );
        assert_eq!(
            directive
                .attributes
                .get_str("directive_arguments")
                .as_deref(),
            Some("picture.png")
        );
        assert_eq!(directive.attributes.get_str("label"), None);
    }

    #[test]
    fn parse_substitution_directive_marker() {
        let normalized = crate::preprocess::normalize_source(
            ".. |name\\ with  spaces| custom:directive:: target\n",
        );
        let mut stream = tokenize(normalized);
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

    #[test]
    fn parse_substitution_directive_with_wrapped_marker() {
        let normalized =
            crate::preprocess::normalize_source(".. |name|\n   custom:directive:: target\n");
        let mut stream = tokenize(normalized);
        stream.consume();

        let directive = parse_directive(&mut stream, &ParserConfig::default()).unwrap();
        let directive = directive.borrow();

        assert_eq!(
            directive.attributes.get_str("marker").as_deref(),
            Some(".. |name|\n   custom:directive::")
        );
        assert_eq!(
            directive.attributes.get_str("label").as_deref(),
            Some("name")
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

    #[test]
    fn parse_indented_line_after_double_colon_as_header_argument() {
        let normalized =
            crate::preprocess::normalize_source(".. |name| replace::\n   replacement\n");
        let mut stream = tokenize(normalized);
        stream.consume();

        let directive = parse_directive(&mut stream, &ParserConfig::default()).unwrap();
        let directive = directive.borrow();

        assert_eq!(
            directive
                .attributes
                .get_str("directive_arguments")
                .as_deref(),
            Some("replacement")
        );
    }

    #[test]
    fn parse_unindented_line_after_double_colon_as_non_header_content() {
        let normalized = crate::preprocess::normalize_source(".. |name| replace::\nreplacement\n");
        let mut stream = tokenize(normalized);
        stream.consume();

        let directive = parse_directive(&mut stream, &ParserConfig::default()).unwrap();

        assert_eq!(
            directive.borrow().attributes.get_str("directive_arguments"),
            None
        );
        assert_eq!(stream.kind_at_cursor(), TK::Word);
    }

    #[test]
    fn blank_line_keeps_indented_text_in_directive_body() {
        let normalized =
            crate::preprocess::normalize_source(".. |name| replace::\n\n   replacement\n");
        let mut stream = tokenize(normalized);
        stream.consume();

        let directive = parse_directive(&mut stream, &ParserConfig::default()).unwrap();
        let directive = directive.borrow();

        assert_eq!(directive.attributes.get_str("directive_arguments"), None);
        assert!(!directive.children.is_empty());
    }
}
