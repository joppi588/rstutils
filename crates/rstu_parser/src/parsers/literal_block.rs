// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use rstu_diagnostics::{Code, Diagnostic};
use rstu_lexer::token::TokenKind as TK;
use rstu_lexer::token_stream::{Position, TokenStream};
use std::debug_assert_matches;
use textwrap;

#[derive(Debug)]
pub enum LiteralBlockType {
    Expanded,
    PartiallyMinimized,
    FullyMinimized,
}

pub(crate) fn parse_literal_block(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert_matches!(
        stream.kind_at_cursor(),
        TK::LiteralBlock | TK::LiteralBlockMinimized | TK::LiteralBlockPartiallyMinimized
    );
    let pos_start = stream.position_at_cursor();
    let block = AstNode::new_ref(NodeClass::LiteralBlock);

    let literal_block_token = stream.consume();
    let literal_block_type = match literal_block_token.kind {
        TK::LiteralBlockMinimized => LiteralBlockType::FullyMinimized,
        TK::LiteralBlock => LiteralBlockType::Expanded,
        TK::LiteralBlockPartiallyMinimized => LiteralBlockType::PartiallyMinimized,
        _ => unreachable!(),
    };
    block.with_attr("type", format!("{literal_block_type:?}"));
    stream.consume_newline();
    if stream.kind_at_cursor() == TK::BlankLine {
        block.push_blank_lines(stream.consume().len());
    }
    if stream.kind_at_cursor() == TK::Indent {
        set_text_indented_content(stream, &block)?;
    } else if stream.kind_at_cursor() != TK::EoF {
        set_text_quoted_content(stream, &block)?;
    } else {
        return Err(Diagnostic::new(
            Code::LiteralBlockMissingContent,
            pos_start,
            stream.position_at_cursor(),
            &[],
        ));
    }

    Ok(block)
}

fn set_text_indented_content(stream: &mut TokenStream, block: &NodeRef) -> Result<(), Diagnostic> {
    let pos_start = stream.position_at_cursor();
    let mut rel_indent = stream.consume().len();
    let mut min_indent = rel_indent;

    let mut text = String::new();
    loop {
        match stream.kind_at_cursor() {
            TK::EoF => {
                break;
            }
            TK::Indent => {
                let indent = stream.consume();
                rel_indent += indent.len();
                text.push_str(&indent.lexeme.to_string());
            }
            TK::Dedent => {
                let dedent_token = stream.token_at_cursor();
                let dedent = dedent_token.len();
                if dedent > rel_indent {
                    stream.update_at_cursor(rstu_lexer::spaces(dedent - rel_indent));
                    break;
                } else if dedent == rel_indent {
                    stream.consume();
                    break;
                } else {
                    stream.consume();
                    rel_indent -= dedent;
                    min_indent = rel_indent;
                    text = textwrap::indent(&text, &" ".repeat(dedent));
                }
            }
            _ => text.push_str(&stream.consume().lexeme),
        }
    }
    block.with_attr("indent", min_indent);

    if text.is_empty() {
        return Err(Diagnostic::new(
            Code::LiteralBlockMissingContent,
            pos_start,
            stream.position_at_cursor(),
            &[],
        ));
    }
    if !matches!(
        // TODO: Error or linter warning? #489
        stream.kind_at_cursor(),
        TK::BlankLine | TK::Dedent | TK::EoF
    ) {
        return Err(Diagnostic::new(
            Code::MissingFinalBlankLine,
            pos_start,
            stream.position_at_eol(),
            &[&"Literal block"],
        ));
    }
    block.with_attr("text", text);
    Ok(())
}

fn set_text_quoted_content(stream: &mut TokenStream, block: &NodeRef) -> Result<(), Diagnostic> {
    let mut text = String::new();
    let mut at_line_start = true;
    let mut marker = None;
    let pos_start = stream.position_at_cursor();
    loop {
        let position = stream.position_at_cursor();
        let token = stream.consume();
        match token.kind {
            TK::BlankLine | TK::EoF => {
                break;
            }
            TK::NewLine => {
                at_line_start = true;
                text.push_str("\n");
            }
            _ => {
                if at_line_start {
                    let first_char = token.lexeme.chars().nth(0).expect("lexeme is not empty.");
                    check_quoted_marker(&mut marker, first_char, position)?;
                    at_line_start = false;
                }
                text.push_str(&token.lexeme);
            }
        }
    }
    if text.is_empty() {
        return Err(Diagnostic::new(
            Code::LiteralBlockMissingContent,
            pos_start,
            stream.position_at_cursor(),
            &[],
        ));
    }

    block.with_attr("text", text);
    Ok(())
}

fn check_quoted_marker(
    // TODO: #551
    marker: &mut Option<char>,
    candidate: char,
    position: Position,
) -> Result<(), Diagnostic> {
    const ALLOWED_MARKERS: &str = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~";

    if !ALLOWED_MARKERS.contains(candidate) {
        return Err(Diagnostic::new(
            Code::LiteralBlockInvalidQuoteMarker,
            position,
            position,
            &[&candidate],
        ));
    }

    if let Some(expected) = marker.filter(|marker| *marker != candidate) {
        return Err(Diagnostic::new(
            Code::LiteralBlockInconsistentQuoteMarker,
            position,
            position,
            &[&expected, &candidate],
        ));
    }

    *marker = Some(candidate);
    Ok(())
}
