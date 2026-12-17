// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use rstu_diagnostics::Diagnostic;
use rstu_lexer::token::TokenKind as TK;
use rstu_lexer::token_stream::TokenStream;
use std::debug_assert_matches;

pub(crate) fn parse_doctest_block(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert_matches!(stream.kind_at_cursor(), TK::DoctestStart);

    let block = AstNode::new_ref(NodeClass::DoctestBlock);
    block.with_attr(
        "text",
        stream.consume_indented_text_until(&[TK::EoF, TK::BlankLine]),
    );
    Ok(block)
}
