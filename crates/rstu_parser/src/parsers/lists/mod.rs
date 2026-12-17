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

use super::block::parse_block;
use crate::ParserConfig;
use rstu_ast::{NodeRef, NodeRefExt};
use rstu_diagnostics::{Code, Diagnostic};
use rstu_lexer::token::{Token, TokenKind as TK};
use rstu_lexer::token_stream::TokenStream;

fn parse_item_body(
    stream: &mut TokenStream,
    dedent_len: usize,
    config: &ParserConfig,
) -> Result<NodeRef, Diagnostic> {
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
    parse_block(stream, config)
}

fn consume_trailing_blank_lines(stream: &mut TokenStream, list: &NodeRef) {
    if stream.kind_at_cursor() == TK::BlankLine {
        let blank_token = stream.consume();
        list.push_blank_lines(blank_token.len());
    }
}
