// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_diagnostics::Diagnostic;
use rstu_token::token::TokenKind as TK;
use rstu_token::token_stream::TokenStream;

pub(crate) fn parse_transition(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert_eq!(stream.kind_at_cursor(), TK::Separator);
    let marker = stream.consume();
    let transition = AstNode::new_ref(NodeClass::Transition);
    transition
        .with_attr(
            "marker_type",
            marker.lexeme.chars().next().unwrap().to_string(),
        )
        .with_attr("marker_len", marker.lexeme.chars().count());
    stream.consume_newline();
    Ok(transition)
}
