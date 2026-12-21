// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use rstu_diagnostics::{Code, Diagnostic, UnexpectedTokenContext};
use rstu_lexer::token::TokenKind as TK;
use rstu_lexer::token_stream::TokenStream;
use std::debug_assert_matches;

pub(crate) fn parse_comment(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert_matches!(stream.kind_at_cursor(), TK::DoubleDot);
    let comment = AstNode::new_ref(NodeClass::Comment);

    // Empty comment: ".."" followed by blank line
    // One line comment: ".. text" followed by any non-indent
    // multi line comment 1: ".. text"
    //                        (optional blankline)
    //                        indented text
    //                    2: ..
    //                         indented text

    stream.consume(); // Comment marker
    let mut text = stream.consume_text_incl_newline();
    if text.trim().is_empty() {
        let kind = stream.kind_at_cursor();
        if kind == TK::BlankLine {
            return Ok(comment);
        }
        if kind != TK::Indent {
            return Err(Diagnostic::new(
                Code::UnexpectedToken,
                stream.position_at_cursor(),
                stream.position_at_cursor_end(),
                &[
                    &UnexpectedTokenContext::Comment,
                    &"Blankline or indent",
                    &kind,
                ],
            ));
        }
    }
    if stream.kind_at_cursor() == TK::BlankLine {
        text += &stream.consume().lexeme;
    }
    if stream.kind_at_cursor() == TK::Indent {
        let base_indent = stream.consume().len();
        comment.with_attr("indent", base_indent);
        text.push_str(&stream.consume_indented_text_until(&[TK::EoF]));
        let dedent = stream.token_at_cursor().len();
        if dedent > base_indent {
            stream.update_at_cursor(rstu_lexer::spaces(dedent - base_indent));
        };
        if dedent == base_indent {
            stream.consume(); // all dedent
        };
    }
    comment.with_attr("text", text);
    Ok(comment)
}
