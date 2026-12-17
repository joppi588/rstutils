// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use super::paragraph::parse_paragraph;
use super::with_hanging_indent;
use rstu_diagnostics::{Code, Diagnostic, UnexpectedTokenContext};
use rstu_token::token::TokenKind as TK;
use rstu_token::token_stream::TokenStream;

pub(crate) fn parse_footnote(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    parse_note(stream, TK::FootNote, NodeClass::Footnote)
}

pub(crate) fn parse_citation(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    parse_note(stream, TK::Citation, NodeClass::Citation)
}

fn parse_note(
    stream: &mut TokenStream,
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
    let paragraph = match stream.token_at(index_next_line).kind {
        TK::Indent => with_hanging_indent(stream, parse_paragraph)?,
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
    note.push_child(paragraph);
    Ok(note)
}
