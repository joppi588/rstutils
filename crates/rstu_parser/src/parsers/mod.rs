// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT
use rstu_ast::NodeRefExt;

use rstu_diagnostics::{Code, Diagnostic, UnexpectedTokenContext};
use rstu_lexer::token::{Token, TokenKind as TK};
use rstu_lexer::token_stream::TokenStream;

pub(crate) mod block;
pub(crate) mod block_quote;
pub(crate) mod comments;
pub(crate) mod definition_list;
pub(crate) mod directives;
pub(crate) mod doctest_block;
pub(crate) mod footnote_citation;
pub(crate) mod hyperlink_reference;
pub(crate) mod inline_markup;
pub(crate) mod line_block;
pub(crate) mod lists;
pub(crate) mod literal_block;
pub(crate) mod paragraph;
pub(crate) mod section;
pub(crate) mod tables;
pub(crate) mod targets;
pub(crate) mod transition;
pub(crate) mod units;

use crate::ParserConfig;
use block::parse_block;
use rstu_ast::{AstNode, NodeClass, NodeRef};

use regex::Regex;
use std::sync::LazyLock;

static REFERENCE_ESCAPE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\(?s:(.))|\\$").unwrap());

fn finish_indented_block(stream: &mut TokenStream, indent: usize) {
    debug_assert!(
        matches!(stream.kind_at_cursor(), TK::Dedent | TK::EoF),
        "expected a dedent or end of file when finishing an indented block"
    );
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
            | TK::Citation
            | TK::EnumeratedListMarker
            | TK::FootNote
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

pub(crate) fn with_hanging_indent<F>(
    stream: &mut TokenStream,
    parser: F,
) -> Result<rstu_ast::NodeRef, Diagnostic>
where
    F: Fn(&mut TokenStream) -> Result<rstu_ast::NodeRef, Diagnostic>,
{
    let index_next_line: usize = stream.find_end_of_line() + 1;
    let indent = match stream.token_at(index_next_line).kind {
        TK::Indent => stream.take_at(index_next_line).len(),
        _ => 0,
    };

    let node = parser(stream)?;

    if stream.kind_at_cursor() == TK::NewLine {
        node.with_attr("finally", "\n");
        stream.consume(); // TODO: This should be part of the inner function. Option: Pass a second post-processing function?
    }

    if indent > 0 {
        node.with_attr("hanging_indent", indent);

        let dedent = stream.token_at_cursor();
        if dedent.kind != TK::Dedent {
            return Err(Diagnostic::new(
                Code::UnexpectedToken,
                stream.position_at_cursor(),
                stream.position_at_cursor_end(),
                &[
                    &UnexpectedTokenContext::HangingIndent,
                    &"Dedent",
                    &dedent.kind,
                ],
            ));
        } else if dedent.len() > indent {
            stream.update_at_cursor(" ".repeat(dedent.len() - indent));
        } else if dedent.len() < indent {
            return Err(Diagnostic::new(
                Code::DedentTooSmall,
                stream.position_at_cursor(),
                stream.position_at_cursor_end(),
                &[&dedent.len(), &indent],
            ));
        } else {
            stream.consume();
        }
    }

    Ok(node)
}

pub(crate) fn normalize_name(reference: &str) -> String {
    REFERENCE_ESCAPE
        .replace_all(reference, "$1")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
