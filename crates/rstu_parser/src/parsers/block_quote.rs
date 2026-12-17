// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use crate::parsers::block::parse_block;
use crate::ParserConfig;
use rstu_diagnostics::{Code, Diagnostic};
use rstu_token::token::TokenKind as TK;
use rstu_token::token_stream::TokenStream;
use std::debug_assert_matches;

pub(crate) fn parse_block_quote(
    stream: &mut TokenStream,
    config: &ParserConfig,
) -> Result<NodeRef, Diagnostic> {
    debug_assert_matches!(stream.kind_at_cursor(), TK::BlankLine);
    let block = AstNode::new_ref(NodeClass::BlockQuote);
    block.push_blank_lines(stream.consume().len());
    block.push_child(parse_block(stream, config)?);
    if !matches!(
        stream.kind_at_cursor(),
        TK::BlankLine | TK::Dedent | TK::EoF
    ) {
        return Err(Diagnostic::new(
            Code::MissingFinalBlankLine,
            stream.position_at_cursor(),
            stream.position_at_eol(),
            &[&"Block quote"],
        ));
    }
    Ok(block)
}
