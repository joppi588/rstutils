// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_diagnostics::{Code, Diagnostic, Diagnostics};

use rstu_parser::token::TokenKind;
use rstu_parser::token_stream::TokenStream;

pub fn diagnose_indentation(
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
                // The lexer places its synthetic EOF closure immediately before EoF.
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

#[cfg(test)]
mod tests {
    use super::*;
    use rstu_diagnostics::Position;
    use rstu_parser::lexer::tokenize;

    fn warnings(input: &str, threshold: usize) -> Diagnostics {
        let mut diagnostics = Diagnostics::default();
        diagnose_indentation(&tokenize(input), threshold, &mut diagnostics);
        diagnostics
    }

    #[test]
    fn warns_on_changes_at_or_below_threshold_in_both_directions() {
        let diagnostics = warnings("root\n a\n   b\n      c\n    d\n   e\nf\n", 2);

        assert_eq!(
            diagnostics
                .warnings
                .iter()
                .map(|warning| warning.code)
                .collect::<Vec<_>>(),
            [
                Code::RelativeIndentTooSmall,
                Code::RelativeIndentTooSmall,
                Code::RelativeDedentTooSmall,
                Code::RelativeDedentTooSmall,
            ]
        );
        assert!(diagnostics.warnings[1].message.contains("2"));
        assert_eq!(
            diagnostics.warnings[0].pos_start,
            Position { line: 2, column: 1 }
        );
        assert_eq!(
            diagnostics.warnings[0].pos_end,
            Position { line: 2, column: 2 }
        );
        assert_eq!(
            diagnostics.warnings[1].pos_start,
            Position { line: 3, column: 2 }
        );
        assert_eq!(
            diagnostics.warnings[1].pos_end,
            Position { line: 3, column: 4 }
        );
        assert_eq!(
            diagnostics.warnings[2].pos_start,
            Position { line: 5, column: 5 }
        );
        assert_eq!(
            diagnostics.warnings[2].pos_end,
            Position { line: 5, column: 5 }
        );
    }

    #[test]
    fn default_threshold_warns_on_one_and_zero_disables_warnings() {
        let input = "root\n child\nroot\n";
        assert_eq!(warnings(input, 1).warnings.len(), 2);
        assert!(warnings(input, 0).warnings.is_empty());
    }

    #[test]
    fn dedent_after_blank_line_uses_following_source_line() {
        let diagnostics = warnings("root\n  child\n\n next\n", 1);
        let warning = &diagnostics.warnings[0];
        assert_eq!(diagnostics.warnings.len(), 1);
        assert_eq!(warning.code, Code::RelativeDedentTooSmall);
        assert_eq!(warning.pos_start, Position { line: 4, column: 2 });
        assert_eq!(warning.pos_end, Position { line: 4, column: 2 });
    }

    #[test]
    fn dedent_to_column_one_warns_but_eof_closure_does_not() {
        let diagnostics = warnings("root\n child\nroot\n", 1);
        assert_eq!(diagnostics.warnings[1].code, Code::RelativeDedentTooSmall);
        assert_eq!(
            diagnostics.warnings[1].pos_start,
            Position { line: 3, column: 1 }
        );

        let diagnostics = warnings("root\n child\n", 1);
        assert_eq!(diagnostics.warnings.len(), 1);
        assert_eq!(diagnostics.warnings[0].code, Code::RelativeIndentTooSmall);

        let diagnostics = warnings("root\n child\n\nroot\n", 1);
        assert_eq!(diagnostics.warnings[1].code, Code::RelativeDedentTooSmall);
        assert_eq!(
            diagnostics.warnings[1].pos_start,
            Position { line: 4, column: 1 }
        );

        let diagnostics = warnings("root\n child\n\n", 1);
        assert_eq!(diagnostics.warnings.len(), 1);
    }

    #[test]
    fn diagnosis_does_not_change_the_stream_or_its_cursor() {
        let mut stream = tokenize("root\n child\n");
        stream.consume();
        let original = stream.clone();
        let mut diagnostics = Diagnostics::default();
        diagnose_indentation(&stream, 1, &mut diagnostics);
        assert_eq!(stream, original);
    }
}
