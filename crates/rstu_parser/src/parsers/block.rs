// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use crate::parse_body_element;
use crate::ParserConfig;
use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_diagnostics::Diagnostic;
use rstu_lexer::token::{Token, TokenKind as TK};
use rstu_lexer::token_stream::TokenStream;

pub(crate) fn parse_block(
    stream: &mut TokenStream,
    config: &ParserConfig,
) -> Result<NodeRef, Diagnostic> {
    let mut block = AstNode::new_ref(NodeClass::Block);
    let mut indent: usize = 0;
    if stream.kind_at_cursor() == TK::Indent {
        let token = stream.consume();
        indent = token.len();
        block.with_attr("indent", indent);
    }
    while !matches!(stream.kind_at_cursor(), TK::Dedent | TK::EoF) {
        parse_body_element(stream, &mut block, config)?;
    }
    finish_block(stream, indent);

    Ok(block)
}

pub(super) fn finish_block(stream: &mut TokenStream, indent: usize) {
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
