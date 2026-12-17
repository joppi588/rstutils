// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use super::with_hanging_indent;
use crate::parsers::paragraph::parse_paragraph;
use rstu_diagnostics::{Code, Diagnostic, UnexpectedTokenContext};
use rstu_lexer::token::TokenKind as TK;
use rstu_lexer::token_stream::TokenStream;
use std::debug_assert_matches;

pub(crate) fn parse_line_block(
    stream: &mut TokenStream,
    indent: usize,
) -> Result<NodeRef, Diagnostic> {
    debug_assert_matches!(
        stream.kind_at_cursor(),
        TK::LineBlock | TK::LineBlockBlankLine
    );

    let block = AstNode::new_ref(NodeClass::LineBlock);
    if indent > 0 {
        block.with_attr("indent", indent);
    }

    loop {
        match stream.kind_at_cursor() {
            TK::LineBlock => {
                let next_token = stream.token_peek_relative(1);
                let new_indent = match next_token.kind {
                    TK::Spaces => next_token.len(),
                    _ => 0,
                };
                if new_indent > indent {
                    block.push_child(parse_line_block(stream, new_indent)?);
                    continue;
                } else if new_indent < indent {
                    break;
                }

                stream.consume(); //line block token
                if indent > 0 {
                    stream.consume();
                } // there is a spaces token
                let line = AstNode::new_ref(NodeClass::Line);

                let paragraph = match stream.kind_at_nextline() {
                    TK::Indent => with_hanging_indent(stream, parse_paragraph)?,
                    TK::LineBlock
                    | TK::LineBlockBlankLine
                    | TK::BlankLine
                    | TK::Dedent
                    | TK::EoF => parse_paragraph(stream)?,
                    kind => {
                        return Err(Diagnostic::new(
                            Code::UnexpectedToken,
                            stream.position_at(stream.find_end_of_line() + 1),
                            stream.position_at_token_end(stream.find_end_of_line() + 1),
                            &[
                                &UnexpectedTokenContext::LineBlock,
                                &"Indent, Dedent, Blankline, LineBlock, LineBlockBlankLine",
                                &kind,
                            ],
                        ));
                    }
                };
                line.push_child(paragraph);
                block.push_child(line);
            }
            TK::LineBlockBlankLine => {
                stream.consume();
                stream.consume_newline();
                block.push_child(AstNode::new_ref(NodeClass::Line));
            }
            _ => break,
        }
    }
    // TODO: Ticket 378 and 395, try to make this check more generic on upper level.
    if indent == 0
        && !matches!(
            stream.kind_at_cursor(),
            TK::BlankLine | TK::Dedent | TK::EoF
        )
    {
        return Err(Diagnostic::new(
            Code::MissingFinalBlankLine,
            stream.position_at_cursor(),
            stream.position_at_eol(),
            &[&"Line Block"],
        ));
    }

    Ok(block)
}
