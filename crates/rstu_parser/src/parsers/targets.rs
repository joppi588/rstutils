// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use super::normalize_name;
use crate::parsers::hyperlink_reference::{
    normalize_uri, parse_reference_expression, parse_reference_plain, parse_reference_token,
};
use crate::with_hanging_indent;
use rstu_diagnostics::{Code, Diagnostic, UnexpectedTokenContext};
use rstu_lexer::token::TokenCategory as TC;
use rstu_lexer::token::TokenKind as TK;
use rstu_lexer::token_stream::TokenStream;

pub(crate) fn parse_inline_target(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert!(stream.kind_at_cursor() == TK::InlineInternalTargetStart);

    let position = stream.position_at_cursor();
    stream.consume(); // inline target marker

    let text = stream.consume_text_until(&[&[TK::BackquoteEnd], TC::PARAGRAPH_END].concat());
    if stream.kind_at_cursor() != TK::BackquoteEnd {
        return Err(Diagnostic::new(
            Code::TargetMissingClosing,
            position,
            stream.position_at_eol(),
            &[&"inline"],
        ));
    }
    stream.consume();
    let target = AstNode::new_ref(NodeClass::Target)
        .with_attr("markup", "inline")
        .with_attr("label", text);
    Ok(target)
}

pub(crate) fn parse_hyperlink_target(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    let marker = stream.consume();
    debug_assert!(matches!(
        marker.kind,
        TK::HyperlinkTarget
            | TK::HyperlinkTargetAnonymous
            | TK::HyperlinkTargetAnonymousShort
            | TK::HyperlinkTargetQuote
    ));

    let target = AstNode::new_ref(NodeClass::Target);
    match marker.kind {
        TK::HyperlinkTargetAnonymous => {
            target.with_attr("markup", "standalone_anonymous");
        }
        TK::HyperlinkTargetAnonymousShort => {
            target.with_attr("markup", "standalone_anonymous_short");
        }
        TK::HyperlinkTarget => {
            let refname = marker
                .lexeme
                .strip_prefix(".. _")
                .and_then(|refname| refname.strip_suffix(':'))
                .expect("There is a refname.");
            target
                .with_attr("label", normalize_name(&refname))
                .with_attr("raw", refname);
        }
        TK::HyperlinkTargetQuote => {
            let position = stream.position_at_cursor();
            stream.consume(); // HyperlinkTargetQuote token

            // TODO: wrap this in a with hanging indent, e.g. have a shared function with inline target above

            let refname = stream.consume_text_until(&[TK::BackquoteEnd, TK::EoF]);
            if stream.consume().kind != TK::BackquoteEnd {
                return Err(Diagnostic::new(
                    Code::TargetMissingClosing,
                    position,
                    stream.position_at_eol(),
                    &[&"reference"],
                ));
            }
            let colon_position = stream.position_at_cursor();
            let colon_expected = stream.consume().lexeme;
            if colon_expected != ":" {
                return Err(Diagnostic::new(
                    Code::UnexpectedToken,
                    colon_position,
                    stream.position_at_cursor(),
                    &[&UnexpectedTokenContext::Target, &":", &colon_expected],
                ));
            }
            target
                .with_attr("label", normalize_name(&refname))
                .with_attr("raw", refname);
        }
        _ => unreachable!(),
    }
    if stream.kind_at_cursor() == TK::Spaces {
        target.push_spaces(stream.consume().len());
    }

    // 1. internal: empty
    // 2. external: uri or e-mail
    //    a: single line, b: multi-line
    // 3. indirect:
    //    a: simple
    //    b: quoted internal ref, single-line
    //    c: quoted internal ref, multi-line
    //    TODO: d: quoted internal ref, starting on next line -> not implemented yet
    match (stream.kind_at_cursor(), stream.kind_at_nextline()) {
        (TK::BackquoteStart, TK::Indent) => {
            target.push_child(with_hanging_indent(stream, parse_reference_expression)?);
            // 3c
        }
        (_, TK::Indent) => {
            target.push_child(with_hanging_indent(stream, parse_reference_plain)?);
            // 2b
        }
        (TK::NewLine, kind) if kind.is(TC::PARAGRAPH_END) => {
            stream.consume(); // 1
        }
        (kind1, kind2) if kind1.is(TC::INLINE_REFERENCE) && kind2.is(TC::PARAGRAPH_END) => {
            if stream.token_peek_relative(1).kind == TK::NewLine {
                target.push_child(parse_reference_token(stream)?); //3a
            } else {
                target.push_child(parse_target_uri_fallback(stream));
            }
            consume_target_newline(stream)?;
        }
        (TK::BackquoteStart, kind2) if kind2.is(TC::PARAGRAPH_END) => {
            target.push_child(parse_reference_expression(stream)?); //3b
            consume_target_newline(stream)?;
        }
        (_, kind2) if kind2.is(TC::PARAGRAPH_END) => {
            target.push_child(parse_reference_plain(stream)?); //2a
        }
        (_, kind2) if !kind2.is(TC::PARAGRAPH_END) => {
            return Err(Diagnostic::new(
                Code::UnexpectedToken,
                stream.position_at(stream.find_end_of_line() + 1),
                stream.position_at_token_end(stream.find_end_of_line() + 1),
                &[&UnexpectedTokenContext::Target, &"Paragraph end", &kind2],
            ));
        }
        _ => {
            return Err(Diagnostic::new(
                Code::TargetHyperlinkMalformed,
                stream.position_at_cursor(),
                stream.position_at_cursor_end(),
                &[],
            ));
        }
    }
    Ok(target)
}

fn parse_target_uri_fallback(stream: &mut TokenStream) -> NodeRef {
    let raw = stream.consume_text_until(TC::EOL);
    AstNode::new_ref(NodeClass::Reference)
        .with_attr("refuri", normalize_uri(&raw))
        .with_attr("raw", raw)
}

fn consume_target_newline(stream: &mut TokenStream) -> Result<(), Diagnostic> {
    let kind = stream.kind_at_cursor();
    if kind != TK::NewLine {
        return Err(Diagnostic::new(
            Code::UnexpectedToken,
            stream.position_at_cursor(),
            stream.position_at_cursor_end(),
            &[&UnexpectedTokenContext::Target, &"Newline", &kind],
        ));
    }
    stream.consume();
    Ok(())
}
