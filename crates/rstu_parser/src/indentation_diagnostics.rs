// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_diagnostics::{Code, Diagnostic, Diagnostics};

use crate::token::TokenKind;
use crate::token_stream::TokenStream;

pub(crate) fn diagnose_indentation(
    stream: &TokenStream,
    min_indent: usize,
    diagnostics: &mut Diagnostics,
) {
    let mut indentation = 0;
    for index in 0..stream.len() {
        let token = stream.token_at(index);
        let width = token.len();
        let position = stream.position_at(index);

        match token.kind {
            TokenKind::Indent => {
                if width <= min_indent {
                    let start = position + indentation;
                    diagnostics.push_warning(Diagnostic::new(
                        Code::RelativeIndentTooSmall,
                        start,
                        start + width,
                        &[&width, &min_indent],
                    ));
                }
                indentation += width;
            }
            TokenKind::Dedent => {
                indentation -= width;
                let eof_closure =
                    index + 2 == stream.len() && stream.token_at(index + 1).kind == TokenKind::EoF;
                if width <= min_indent && !eof_closure {
                    let mut start = position + indentation;
                    for following in index + 1..stream.len() {
                        let following_token = stream.token_at(following);
                        if matches!(
                            following_token.kind,
                            TokenKind::BlankLine | TokenKind::NewLine | TokenKind::Dedent
                        ) {
                            continue;
                        }
                        if following_token.kind != TokenKind::EoF {
                            let following_position = stream.position_at(following);
                            if following_position.line > start.line {
                                start = following_position + indentation;
                            }
                        }
                        break;
                    }
                    diagnostics.push_warning(Diagnostic::new(
                        Code::RelativeDedentTooSmall,
                        start,
                        start,
                        &[&width, &min_indent],
                    ));
                }
            }
            _ => {}
        }
    }
}
