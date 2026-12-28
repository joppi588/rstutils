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
use rstu_ast::{NodeRef, NodeRefExt};

use rstu_lexer::token::TokenKind as TK;
use rstu_lexer::token_stream::TokenStream;

fn consume_trailing_blank_lines(stream: &mut TokenStream, list: &NodeRef) {
    if stream.kind_at_cursor() == TK::BlankLine {
        let blank_token = stream.consume();
        list.push_blank_lines(blank_token.len());
    }
}
