// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use super::consume_trailing_blank_lines;
use crate::parsers::block::parse_block;
use crate::parsers::prepare_item_body;
use crate::ParserConfig;
use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_diagnostics::{Code, Diagnostic};
use rstu_lexer::token::{
    TokenKind as TK, DOS_OPTIONS_MATCH, LONG_OPTIONS_MATCH, SHORT_OPTIONS_MATCH,
};
use rstu_lexer::token_stream::TokenStream;
use std::debug_assert_matches;

#[derive(Debug, PartialEq)]
struct InvalidOption {
    text: String,
    // Byte offset of `text` relative to the start of the parsed input.
    offset: usize,
}

pub(crate) fn parse_option_list(
    stream: &mut TokenStream,
    config: &ParserConfig,
) -> Result<NodeRef, Diagnostic> {
    debug_assert_matches!(stream.kind_at_cursor(), TK::Option);

    let list = AstNode::new_ref(NodeClass::OptionList);

    while stream.kind_at_cursor() == TK::Option {
        let position = stream.position_at_cursor();
        let option_item = AstNode::new_ref(NodeClass::OptionListItem);
        let mut dedent_len: usize = 0;
        let mut text = String::new();

        loop {
            let token = stream.token_at_cursor();
            if token.kind == TK::NewLine {
                break;
            }

            dedent_len += token.len();
            if token.kind == TK::Spaces && token.len() >= 2 {
                stream.consume();
                break;
            }

            text.push_str(&token.lexeme);
            stream.consume();
        }
        let option_group = parse_option_group(&text).map_err(|error| {
            let error_position = position.advance(&text[..error.offset]);
            Diagnostic::new(
                Code::InvalidOption,
                error_position,
                error_position + error.text.chars().count(),
                &[&error.text],
            )
        })?;
        option_item.push_child(option_group);
        prepare_item_body(stream, TK::Option, dedent_len)?;
        option_item.push_child(parse_block(stream, config)?);
        list.push_child(option_item);
        consume_trailing_blank_lines(stream, &list);
    }

    Ok(list)
}

fn parse_option_group(text: &str) -> Result<NodeRef, InvalidOption> {
    let option_group = AstNode::new_ref(NodeClass::OptionGroup);
    let mut offset = 0;
    for option_text in text.split(',') {
        let option = parse_option(option_text).map_err(|error| InvalidOption {
            offset: offset + error.offset,
            ..error
        })?;
        option_group.push_child(option);
        offset += option_text.len() + 1;
    }
    Ok(option_group)
}

fn parse_option(text: &str) -> Result<NodeRef, InvalidOption> {
    let option = AstNode::new_ref(NodeClass::Option);
    let captures = [
        &SHORT_OPTIONS_MATCH,
        &LONG_OPTIONS_MATCH,
        &DOS_OPTIONS_MATCH,
    ]
    .iter()
    .find_map(|regex| regex.captures(text));

    match captures {
        Some(caps) => {
            for (name, group) in [("arg", 3), ("delimiter", 2)] {
                if !caps[group].is_empty() {
                    option.with_attr(name, caps[group].to_string());
                }
            }
            option.with_attr("option_string", caps[1].to_string());
            Ok(option)
        }
        None => Err(InvalidOption {
            text: text.to_string(),
            offset: 0,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_option;

    #[test]
    fn parse_short_option_argument() {
        let result = parse_option("-a arg").expect("Can be parsed.");
        let attrs = &result.borrow().attributes;

        assert_eq!(attrs.get_str("option_string"), Some("-a".to_string()));
        assert_eq!(attrs.get_str("delimiter"), Some(" ".to_string()));
        assert_eq!(attrs.get_str("arg"), Some("arg".to_string()));
    }

    #[test]
    fn parse_old_gnu_option_argument() {
        let result = parse_option("+b file").expect("Can be parsed.");
        let attrs = &result.borrow().attributes;

        assert_eq!(attrs.get_str("option_string"), Some("+b".to_string()));
        assert_eq!(attrs.get_str("delimiter"), Some(" ".to_string()));
        assert_eq!(attrs.get_str("arg"), Some("file".to_string()));
    }

    /// GIVEN a long option with digits in its name and argument
    /// WHEN the option is parsed
    /// THEN its option string, delimiter, and argument are preserved
    #[test]
    fn parse_long_option_with_alphanumeric_name_and_argument() {
        let result = parse_option("--long1=arg1").expect("Can be parsed.");
        let attrs = &result.borrow().attributes;

        assert_eq!(attrs.get_str("option_string"), Some("--long1".to_string()));
        assert_eq!(attrs.get_str("delimiter"), Some("=".to_string()));
        assert_eq!(attrs.get_str("arg"), Some("arg1".to_string()));
    }
}
