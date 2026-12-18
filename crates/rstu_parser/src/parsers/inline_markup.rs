// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT
use crate::parsers::hyperlink_reference::{parse_reference_expression, parse_reference_token};
use crate::parsers::targets::parse_inline_target;
use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_diagnostics::{Code, Diagnostic};
use rstu_lexer::token::{TokenCategory as TC, TokenKind as TK};
use rstu_lexer::token_stream::TokenStream;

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

    let pos_start = stream.position_at_cursor();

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
                pos_start,
                stream.position_at_eol(),
                &[&"interpreted text or reference"],
            ));
        }
    };
    Ok(node)
}

pub(crate) fn parse_prefix_role(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert!(stream.kind_at_cursor() == TK::RolePrefix);

    let pos_start = stream.position_at_cursor();
    let token = stream.consume();
    let text = stream.consume_text_until(&[TC::BACKQUOTE, &[TK::EoF]].concat());
    let pos_end = stream.position_at_cursor();
    let end_token = stream.consume();

    match end_token.kind {
        TK::RolePostfix => {
            return Err(Diagnostic::new(
                Code::RolePrefixAndPostfix,
                pos_start,
                pos_end,
                &[],
            ));
        }
        TK::HyperlinkReferenceEnd | TK::HyperlinkReferenceAnonymousEnd => {
            return Err(Diagnostic::new(
                Code::RoleReferenceMismatch,
                pos_start,
                pos_end,
                &[],
            ));
        }
        TK::BackquoteEnd => {}
        _ => {
            return Err(Diagnostic::new(
                Code::InlineMissingClosing,
                pos_start,
                stream.position_at_eol(),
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

    let pos_start = stream.position_at_cursor();
    stream.consume();
    let text = consume_text_until_markup_end(stream, TK::StrongEnd, TK::StrongStart, "**");
    let pos_line_end = stream.position_at_eol();
    let end_token = stream.consume();
    if !matches!(end_token.kind, TK::StrongEnd | TK::StrongStart) {
        return Err(Diagnostic::new(
            Code::InlineMissingClosing,
            pos_start,
            pos_line_end,
            &[&TK::StrongStart],
        ));
    }
    Ok(AstNode::new_ref(NodeClass::Strong).with_attr("text", text))
}

pub(crate) fn parse_emphasis(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert!(stream.kind_at_cursor() == TK::EmphasisStart);

    let pos_start = stream.position_at_cursor();
    stream.consume();
    let text = consume_text_until_markup_end(stream, TK::EmphasisEnd, TK::EmphasisStart, "*");
    let pos_line_end = stream.position_at_eol();
    let end_token = stream.consume();
    if !matches!(end_token.kind, TK::EmphasisEnd | TK::EmphasisStart) {
        return Err(Diagnostic::new(
            Code::InlineMissingClosing,
            pos_start,
            pos_line_end,
            &[&TK::EmphasisStart],
        ));
    }
    Ok(AstNode::new_ref(NodeClass::Emphasis).with_attr("text", text))
}

fn consume_text_until_markup_end(
    stream: &mut TokenStream,
    end_kind: TK,
    start_kind: TK,
    delimiter: &str,
) -> String {
    let mut stop_kinds = vec![end_kind, start_kind];
    stop_kinds.extend_from_slice(TC::PARAGRAPH_END);

    let mut text = String::new();
    loop {
        let kind = stream.kind_at_cursor();
        if kind.is(&stop_kinds) {
            break;
        }

        if kind == TK::Uri && split_uri_markup_end(stream, end_kind, delimiter) {
            text.push_str(&stream.consume().lexeme);
            break;
        }

        text.push_str(&stream.consume().lexeme);
    }
    text
}

fn split_uri_markup_end(stream: &mut TokenStream, end_kind: TK, delimiter: &str) -> bool {
    let uri = stream.token_at_cursor().lexeme;
    let Some(uri_prefix) = uri.strip_suffix(delimiter) else {
        return false;
    };
    let Some(before_delimiter) = uri_prefix.chars().next_back() else {
        return false;
    };
    let next_token = stream.token_peek_relative(1);
    // The lexer uses its final synthetic newline as URI boundary context but does not emit it.
    let Some(after_delimiter) = next_token
        .lexeme
        .chars()
        .next()
        .or_else(|| (next_token.kind == TK::EoF).then_some('\n'))
    else {
        return false;
    };

    let candidate = format!("{before_delimiter}{delimiter}{after_delimiter}");
    if !end_kind.regex().is_match(&candidate) {
        return false;
    }

    stream.split_suffix_at_cursor(delimiter, end_kind)
}

#[cfg(test)]
mod tests {
    use super::{parse_emphasis, parse_strong};
    use crate::test_common::tokenize_with_defaults;
    use crate::token::TokenKind as TK;
    use rstu_ast::NodeClass;

    fn stream_at_markup(input: &str, kind: TK) -> crate::token_stream::TokenStream {
        let mut stream = tokenize_with_defaults(input);
        while stream.kind_at_cursor() != kind {
            assert_ne!(stream.kind_at_cursor(), TK::EoF);
            stream.consume();
        }
        stream
    }

    /// GIVEN a URI token that includes a strong closing delimiter
    /// WHEN strong markup is parsed
    /// THEN the delimiter closes strong text and is excluded from its content
    #[test]
    fn strong_closes_on_uri_suffix() {
        let mut stream = stream_at_markup("**example:**", TK::StrongStart);
        assert_eq!(
            stream
                .tokens()
                .iter()
                .find(|token| token.kind == TK::Uri)
                .map(|token| token.lexeme.as_str()),
            Some("example:**")
        );

        let strong = parse_strong(&mut stream).unwrap();

        assert_eq!(strong.borrow().class, NodeClass::Strong);
        assert_eq!(
            strong.borrow().attributes.get_str("text").as_deref(),
            Some("example:")
        );
    }

    /// GIVEN a URI token that includes an emphasis closing delimiter
    /// WHEN emphasis markup is parsed
    /// THEN the delimiter closes emphasis and is excluded from its content
    #[test]
    fn emphasis_closes_on_uri_suffix() {
        let mut stream = stream_at_markup("*example:*", TK::EmphasisStart);

        let emphasis = parse_emphasis(&mut stream).unwrap();

        assert_eq!(emphasis.borrow().class, NodeClass::Emphasis);
        assert_eq!(
            emphasis.borrow().attributes.get_str("text").as_deref(),
            Some("example:")
        );
    }

    /// GIVEN a URI token followed by punctuation that cannot close strong markup
    /// WHEN strong markup is parsed
    /// THEN the asterisks remain URI text and the closing delimiter is reported missing
    #[test]
    fn uri_suffix_does_not_close_markup_before_invalid_boundary() {
        let mut stream = stream_at_markup("**example:**^", TK::StrongStart);

        let error = parse_strong(&mut stream).unwrap_err();

        assert_eq!(error.code, crate::Code::InlineMissingClosing);
    }
}

pub(crate) fn parse_inline_literal(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert!(stream.kind_at_cursor() == TK::InlineLiteralStart);

    let pos_start = stream.position_at_cursor();
    stream.consume();
    let text = stream.consume_text_until(
        &[
            &[TK::InlineLiteralEnd, TK::InlineLiteralStart],
            TC::PARAGRAPH_END,
        ]
        .concat(),
    );
    let pos_line_end = stream.position_at_eol();
    let end_token = stream.consume();
    if !matches!(
        end_token.kind,
        TK::InlineLiteralEnd | TK::InlineLiteralStart
    ) {
        return Err(Diagnostic::new(
            Code::InlineMissingClosing,
            pos_start,
            pos_line_end,
            &[&TK::InlineLiteralStart],
        ));
    }
    Ok(AstNode::new_ref(NodeClass::Literal).with_attr("text", text))
}
