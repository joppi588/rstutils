// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_config::ParserConfig;

use crate::parsers::block::parse_block;

use super::paragraph::parse_paragraph;
use super::with_hanging_indent;
use rstu_diagnostics::{Code, Diagnostic, UnexpectedTokenContext};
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
    let index_next_line: usize = stream.find_end_of_line() + 1;
    let block = match stream.token_at(index_next_line).kind {
        TK::Indent => with_hanging_indent(stream, |stream| parse_block(stream, config))?,
        kind if matches!(kind, TK::BlankLine | TK::EoF) || (kind == token_kind) => {
            parse_paragraph(stream)?
        }
        kind => {
            return Err(Diagnostic::new(
                Code::UnexpectedToken,
                stream.position_at(index_next_line),
                stream.position_at_token_end(index_next_line),
                &[
                    &UnexpectedTokenContext::Footnote,
                    &format_args!("Indent, Blankline or {token_kind}"),
                    &kind,
                ],
            ));
        }
    };
    note.push_child(block);
    Ok(note)
}
