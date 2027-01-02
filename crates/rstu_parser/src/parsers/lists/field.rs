// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use super::consume_trailing_blank_lines;
use crate::parsers::block::parse_block;
use crate::parsers::{parse_item_body_raw, prepare_item_body};
use crate::units;

use crate::{FieldMode, ParserConfig};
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
            FieldMode::Raw => {
                prepare_item_body(stream, TK::Field, dedent_len)?;
                parse_item_body_raw(stream)?
            }
            FieldMode::Rst => {
                prepare_item_body(stream, TK::Field, dedent_len)?;
                parse_block(stream, config)?
            }
            FieldMode::Value => {
                let start = stream.position_at_cursor();
                let end = stream.position_at_eol();
                prepare_item_body(stream, TK::Field, dedent_len)?;
                let raw = parse_item_body_raw(stream)?;
                let text = raw
                    .borrow()
                    .attributes
                    .get_str("text")
                    .expect("raw field text");
                units::parse_value(&text, start, end)?
            }
        };

        item.push_child(field_value);
        list.push_child(item);
        consume_trailing_blank_lines(stream, &list);
    }

    Ok(list)
}
