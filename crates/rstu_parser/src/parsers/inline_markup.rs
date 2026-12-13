// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT
use crate::parsers::hyperlink_reference::{parse_reference_expression, parse_reference_token};
use crate::parsers::targets::parse_inline_target;
use crate::token::{TokenCategory as TC, TokenKind as TK};
use crate::token_stream::TokenStream;
use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_diagnostics::{Code, Diagnostic};

pub(crate) fn parse_inline_markup(stream: &mut TokenStream) -> Result<Option<NodeRef>, Diagnostic> {
    let node = match stream.kind_at_cursor() {
        TK::RolePrefix => parse_prefix_role(stream)?,
        TK::StrongStart => parse_strong(stream)?,
        TK::EmphasisStart => parse_emphasis(stream)?,
        TK::InlineLiteralStart => parse_inline_literal(stream)?,
        kind if kind.is(TC::INLINE_REFERENCE) => parse_reference_token(stream)?,
        TK::InlineInternalTargetStart => parse_inline_target(stream)?,
        TK::BackquoteStart => parse_interpreted_or_ref(stream)?,
        _ => return Ok(None),
    };
    Ok(Some(node))
}

pub(crate) fn parse_interpreted_or_ref(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert!(stream.kind_at_cursor() == TK::BackquoteStart);

    let position = stream.position_at_cursor();

    let end_kind_index = stream
        .find_next_kind(&[TC::BACKQUOTE, TC::PARAGRAPH_END].concat())
        .expect("At least find EoF");
    let end_kind = stream.token_at(end_kind_index).kind;

    let node = match end_kind {
        TK::HyperlinkReferenceAnonymousEnd | TK::HyperlinkReferenceEnd => {
            parse_reference_expression(stream)?.with_attr("markup", "inline")
        }
        TK::BackquoteEnd => {
            stream.consume(); // Starting Backquote
            let text = stream.consume_text_until(&[TK::BackquoteEnd]);
            stream.consume(); // Closing Backquote
            AstNode::new_ref(NodeClass::InterpretedText).with_attr("text", text)
        }
        TK::RolePostfix => {
            stream.consume();
            let text = stream.consume_text_until(&[TK::RolePostfix]);
            let role_lexeme = &stream.consume().lexeme;
            AstNode::new_ref(NodeClass::InterpretedText)
                .with_attr("text", text)
                .with_attr("role", &role_lexeme[2..role_lexeme.len() - 1])
                .with_attr("pos", "postfix".to_owned())
        }
        _ => {
            return Err(Diagnostic::new(
                Code::InlineMissingClosing,
                position,
                stream.position_at_eol(),
                &[&"interpreted text or reference"],
            ));
        }
    };
    Ok(node)
}

pub(crate) fn parse_prefix_role(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert!(stream.kind_at_cursor() == TK::RolePrefix);

    let position_start = stream.position_at_cursor();
    let token = stream.consume();
    let text = stream.consume_text_until(&[TC::BACKQUOTE, &[TK::EoF]].concat());
    let position_end = stream.position_at_cursor();
    let line_end = stream.position_at_eol();
    let end_token = stream.consume();
    let end_position = position_end + end_token.lexeme.chars().count();

    match end_token.kind {
        TK::RolePostfix => {
            return Err(Diagnostic::new(
                Code::RolePrefixAndPostfix,
                position_end,
                end_position,
                &[],
            ));
        }
        TK::HyperlinkReferenceEnd | TK::HyperlinkReferenceAnonymousEnd => {
            return Err(Diagnostic::new(
                Code::RoleReferenceMismatch,
                position_end,
                end_position,
                &[],
            ));
        }
        TK::BackquoteEnd => {}
        _ => {
            return Err(Diagnostic::new(
                Code::InlineMissingClosing,
                position_start,
                line_end,
                &[&token.kind],
            ));
        }
    }

    let role = &token.lexeme;
    Ok(AstNode::new_ref(NodeClass::InterpretedText)
        .with_attr("role", &role[1..role.len() - 2])
        .with_attr("pos", "prefix".to_owned())
        .with_attr("text", text))
}

pub(crate) fn parse_strong(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert!(stream.kind_at_cursor() == TK::StrongStart);

    let position = stream.position_at_cursor();
    stream.consume();
    let text =
        // In some cases, both StrongStart and StrongEnd tokens match, and the lexer selects StrongStart then.
        stream.consume_text_until(&[&[TK::StrongEnd, TK::StrongStart], TC::PARAGRAPH_END].concat());
    let line_end = stream.position_at_eol();
    let end_token = stream.consume();
    if !matches!(end_token.kind, TK::StrongEnd | TK::StrongStart) {
        return Err(Diagnostic::new(
            Code::InlineMissingClosing,
            position,
            line_end,
            &[&TK::StrongStart],
        ));
    }
    Ok(AstNode::new_ref(NodeClass::Strong).with_attr("text", text))
}

pub(crate) fn parse_emphasis(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert!(stream.kind_at_cursor() == TK::EmphasisStart);

    let position = stream.position_at_cursor();
    stream.consume();
    let text = stream
        .consume_text_until(&[&[TK::EmphasisEnd, TK::EmphasisStart], TC::PARAGRAPH_END].concat());
    let line_end = stream.position_at_eol();
    let end_token = stream.consume();
    if !matches!(end_token.kind, TK::EmphasisEnd | TK::EmphasisStart) {
        return Err(Diagnostic::new(
            Code::InlineMissingClosing,
            position,
            line_end,
            &[&TK::EmphasisStart],
        ));
    }
    Ok(AstNode::new_ref(NodeClass::Emphasis).with_attr("text", text))
}

pub(crate) fn parse_inline_literal(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert!(stream.kind_at_cursor() == TK::InlineLiteralStart);

    let position = stream.position_at_cursor();
    stream.consume();
    let text = stream.consume_text_until(
        &[
            &[TK::InlineLiteralEnd, TK::InlineLiteralStart],
            TC::PARAGRAPH_END,
        ]
        .concat(),
    );
    let line_end = stream.position_at_eol();
    let end_token = stream.consume();
    if !matches!(
        end_token.kind,
        TK::InlineLiteralEnd | TK::InlineLiteralStart
    ) {
        return Err(Diagnostic::new(
            Code::InlineMissingClosing,
            position,
            line_end,
            &[&TK::InlineLiteralStart],
        ));
    }
    Ok(AstNode::new_ref(NodeClass::Literal).with_attr("text", text))
}
