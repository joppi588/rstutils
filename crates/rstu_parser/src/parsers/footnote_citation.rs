// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_config::ParserConfig;

use crate::parsers::block::parse_block;
use crate::parsers::prepare_item_body;

use rstu_diagnostics::Diagnostic;
use rstu_lexer::token::TokenKind as TK;
use rstu_lexer::token_stream::TokenStream;

pub(crate) fn parse_footnote(
    stream: &mut TokenStream,
    config: &ParserConfig,
) -> Result<NodeRef, Diagnostic> {
    parse_note(stream, config, TK::FootNote, NodeClass::Footnote)
}

pub(crate) fn parse_citation(
    stream: &mut TokenStream,
    config: &ParserConfig,
) -> Result<NodeRef, Diagnostic> {
    parse_note(stream, config, TK::Citation, NodeClass::Citation)
}

fn parse_note(
    stream: &mut TokenStream,
    config: &ParserConfig,
    token_kind: TK,
    node_class: NodeClass,
) -> Result<NodeRef, Diagnostic> {
    debug_assert_eq!(stream.kind_at_cursor(), token_kind);

    let marker = stream.consume().lexeme;
    let label = marker
        .strip_prefix(".. [")
        .and_then(|marker| marker.strip_suffix(']'))
        .unwrap_or_default();
    let note = AstNode::new_ref(node_class);
    note.with_attr("label", label);

    if stream.kind_at_cursor() == TK::Spaces {
        stream.consume();
    }
    prepare_item_body(stream, token_kind, marker.len())?;
    note.push_child(parse_block(stream, config)?);
    Ok(note)
}
