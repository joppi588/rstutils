// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT
use crate::parsers::paragraph::parse_paragraph;
use crate::token::TokenKind as TK;
use crate::token_stream::TokenStream;
use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_diagnostics::{Code, Diagnostic};

pub fn parse_section_header(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    let section = AstNode::new_ref(NodeClass::Section);

    let start_position = stream.position_at_cursor();
    let mut opening_style: Option<String> = None;

    if stream.kind_at_cursor() == TK::Separator {
        let opening_token = stream.consume();
        opening_style = Some(opening_token.lexeme[..1].to_string());
        section.with_attr("marker_len_opening", opening_token.len());
        stream.consume_newline();
    }
    let title = AstNode::new_ref(NodeClass::Title);
    let content;
    if stream.kind_at_cursor() == TK::Indent {
        title.with_attr("indent", stream.consume().len());
        content = parse_paragraph(stream)?;
        stream.consume(); // Dedent
    } else {
        content = parse_paragraph(stream)?;
    }
    title.push_child(content);
    section.push_child(title);

    if stream.kind_at_cursor() != TK::Separator {
        return Err(Diagnostic::new(
            Code::SectionTitleMissingClosing,
            start_position,
            stream.position_at_eol(),
            &[],
        ));
    }
    let closing_position = stream.position_at_cursor();
    let closing_token = stream.consume();
    let closing_style: String = closing_token.lexeme[..1].to_string();
    let closing_len = closing_token.len();

    if let Some(opening_style) = opening_style.filter(|style| style != &closing_style) {
        return Err(Diagnostic::new(
            Code::SectionTitleUnbalancedStyle,
            start_position,
            closing_position + closing_token.lexeme.chars().count(),
            &[&opening_style, &closing_style],
        ));
    }

    section
        .with_attr("section_marker", closing_style)
        .with_attr("marker_len", closing_len);

    stream.consume_newline();
    Ok(section)
}
