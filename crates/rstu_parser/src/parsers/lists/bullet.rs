// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use super::consume_trailing_blank_lines;
use crate::parsers::block::parse_block;
use crate::parsers::prepare_item_body;
use crate::ParserConfig;
use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_diagnostics::{Code, Diagnostic};
use rstu_lexer::token::TokenKind as TK;
use rstu_lexer::token_stream::TokenStream;
use std::debug_assert_matches;

pub(crate) fn parse_bullet_list(
    stream: &mut TokenStream,
    config: &ParserConfig,
) -> Result<NodeRef, Diagnostic> {
    debug_assert_matches!(stream.kind_at_cursor(), TK::BulletListMarker);

    let list = AstNode::new_ref(NodeClass::BulletList);
    let mut marker: Option<String> = None;

    while stream.kind_at_cursor() == TK::BulletListMarker {
        let item = AstNode::new_ref(NodeClass::BulletListItem);
        let position = stream.position_at_cursor();
        let marker_token = stream.consume();
        item.with_attr("marker", marker_token.lexeme.clone());
        if let Some(existing_marker) = &marker {
            if existing_marker != &marker_token.lexeme {
                return Err(Diagnostic::new(
                    Code::ListStyle,
                    position,
                    stream.position_at_cursor(),
                    &[&existing_marker, &marker_token.lexeme],
                ));
            }
        } else {
            marker = Some(marker_token.lexeme);
        }

        prepare_item_body(stream, TK::BulletListMarker, 1)?;
        item.push_child(parse_block(stream, config)?);
        list.push_child(item);
        consume_trailing_blank_lines(stream, &list);
    }

    Ok(list)
}
