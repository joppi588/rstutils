// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

mod bullet;
mod enumerated;
mod field;
mod option;

pub(crate) use bullet::parse_bullet_list;
pub(crate) use enumerated::parse_enumerated_list;
pub(crate) use field::parse_field_list;
pub(crate) use option::parse_option_list;
use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use super::block::parse_block;
use super::finish_indented_block;
use crate::ParserConfig;
use rstu_diagnostics::{Code, Diagnostic};
use rstu_lexer::token::{Token, TokenKind as TK};
use rstu_lexer::token_stream::TokenStream;

fn prepare_item_body(stream: &mut TokenStream, dedent_len: usize) -> Result<(), Diagnostic> {
    let mut dedent_len = dedent_len;

    if stream.kind_at_cursor() == TK::Spaces {
        dedent_len += stream.consume().len();
    }

    let next_line = stream.find_end_of_line() + 1;
    let indent_ahead_index = match stream.token_at(next_line).kind {
        TK::Indent => Some(next_line),
        TK::BlankLine if stream.token_at(next_line + 1).kind == TK::Indent => Some(next_line + 1),
        _ => None,
    };

    match indent_ahead_index {
        Some(indent_index) => {
            let indent_token = stream.take_at(indent_index);
            if (indent_token.len() <= dedent_len) || (stream.kind_at_cursor() == TK::NewLine) {
                stream.insert_at_cursor(indent_token);
            } else {
                stream.insert_at_cursor(Token::indent(dedent_len));
                stream.insert_at(
                    indent_index + 1,
                    Token::indent(indent_token.len() - dedent_len),
                );
            }
        }
        None => match stream.token_at(next_line).kind {
            TK::Field
            | TK::BulletListMarker
            | TK::EnumeratedListMarker
            | TK::Option
            | TK::EoF
            | TK::Dedent
            | TK::BlankLine => {
                stream.insert_at_cursor(Token::indent(dedent_len));
                stream.insert_at(next_line + 1, Token::dedent(dedent_len));
            }
            _ => {
                return Err(Diagnostic::new(
                    Code::ListEnd,
                    stream.position_at(next_line),
                    stream.position_at_token_end(next_line),
                    &[],
                ));
            }
        },
    }
    Ok(())
}

fn parse_item_body(
    stream: &mut TokenStream,
    dedent_len: usize,
    config: &ParserConfig,
) -> Result<NodeRef, Diagnostic> {
    prepare_item_body(stream, dedent_len)?;
    parse_block(stream, config)
}

fn parse_item_body_raw(stream: &mut TokenStream, dedent_len: usize) -> Result<NodeRef, Diagnostic> {
    prepare_item_body(stream, dedent_len)?;
    let indent = stream.consume().len();
    let raw = AstNode::new_ref(NodeClass::RawContent);
    raw.with_attr("indent", indent)
        .with_attr("text", stream.consume_indented_text_until(&[TK::EoF]));
    finish_indented_block(stream, indent);
    Ok(raw)
}

fn consume_trailing_blank_lines(stream: &mut TokenStream, list: &NodeRef) {
    if stream.kind_at_cursor() == TK::BlankLine {
        let blank_token = stream.consume();
        list.push_blank_lines(blank_token.len());
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_item_body, parse_item_body_raw};
    use crate::ParserConfig;
    use rstu_ast::NodeClass;
    use rstu_diagnostics::Code;
    use rstu_lexer::token::TokenKind as TK;
    use rstu_lexer::tokenize;

    #[test]
    fn raw_item_body_preserves_content_and_boundaries() {
        for (input, expected, next) in [
            (":x: *text*\n:next: value\n", "*text*\n", TK::Field),
            (
                ":x: first\n     second\n:next: value\n",
                "first\n second\n",
                TK::Field,
            ),
            (
                ":x:\n  first\n    second\n  third\n:next: value\n",
                "\nfirst\n  second\nthird\n",
                TK::Field,
            ),
            (
                ":x: first\n\n  second\n:next: value\n",
                "first\n\nsecond\n",
                TK::Field,
            ),
            (":x: first\n\n:next: value\n", "first\n", TK::BlankLine),
            (":x: first", "first", TK::Indent),
        ] {
            let mut stream = tokenize(input);
            stream.consume();
            let marker_len = stream.consume().len();
            let raw = parse_item_body_raw(&mut stream, marker_len).unwrap();

            let raw = raw.borrow();
            assert_eq!(raw.class, NodeClass::RawContent, "{input:?}");
            assert_eq!(
                raw.attributes.get_str("text").as_deref(),
                Some(expected),
                "{input:?}"
            );
            assert_eq!(stream.kind_at_cursor(), next, "{input:?}");
        }
    }

    #[test]
    fn raw_item_body_matches_block_boundaries() {
        for input in [
            ":x: value\n:next: value\n",
            ":x:\n  first\n  second\n:next: value\n",
            ":x: first\n\n:next: value\n",
            ":x: first",
        ] {
            let mut raw_stream = tokenize(input);
            raw_stream.consume();
            let marker_len = raw_stream.consume().len();
            let mut block_stream = raw_stream.clone();
            parse_item_body_raw(&mut raw_stream, marker_len).unwrap();
            parse_item_body(&mut block_stream, marker_len, &ParserConfig::default()).unwrap();
            assert_eq!(
                raw_stream.token_at_cursor(),
                block_stream.token_at_cursor(),
                "{input:?}"
            );
        }
    }

    #[test]
    fn raw_item_body_keeps_outer_dedent() {
        let mut raw_stream = tokenize("  :x: first\n      second\noutside\n");
        raw_stream.consume();
        raw_stream.consume();
        let marker_len = raw_stream.consume().len();
        let mut block_stream = raw_stream.clone();

        let raw = parse_item_body_raw(&mut raw_stream, marker_len).unwrap();
        parse_item_body(&mut block_stream, marker_len, &ParserConfig::default()).unwrap();

        assert_eq!(
            raw.borrow().attributes.get_str("text").as_deref(),
            Some("first\nsecond\n")
        );
        assert_eq!(raw_stream.kind_at_cursor(), TK::Dedent);
        assert_eq!(raw_stream.token_at_cursor(), block_stream.token_at_cursor());
        assert_eq!(raw_stream.token_at_cursor().len(), 2);
    }

    #[test]
    fn raw_item_body_reports_the_same_list_end() {
        let mut raw_stream = tokenize(":x: value\nunindented\n");
        raw_stream.consume();
        let marker_len = raw_stream.consume().len();
        let mut block_stream = raw_stream.clone();

        let raw_error = parse_item_body_raw(&mut raw_stream, marker_len).unwrap_err();
        let block_error =
            parse_item_body(&mut block_stream, marker_len, &ParserConfig::default()).unwrap_err();
        assert_eq!(raw_error.code, Code::ListEnd);
        assert_eq!(raw_error.code, block_error.code);
    }
}
