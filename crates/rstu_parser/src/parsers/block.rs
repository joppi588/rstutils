// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use crate::parse_body_element;
use crate::parser_errors::ParserError;
use crate::token::{Token, TokenKind as TK};
use crate::token_stream::TokenStream;
use crate::ParserConfig;
use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

pub(crate) fn parse_block(
    stream: &mut TokenStream,
    config: &ParserConfig,
) -> Result<NodeRef, ParserError> {
    let mut block = AstNode::new_ref(NodeClass::Block);
    let mut indent: usize = 0;
    if stream.token_at_cursor().kind == TK::Indent {
        let token = stream.consume();
        indent = token.len();
        block.with_attr("indent", indent);
    }
    while stream.token_at_cursor().kind != TK::Dedent {
        parse_body_element(stream, &mut block, config)?;
    }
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

    Ok(block)
}
