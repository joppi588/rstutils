// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_diagnostics::{Code, Diagnostic, Diagnostics};

use rstu_config::ParserConfig;
use rstu_lexer::token::TokenKind;
use rstu_lexer::token_stream::TokenStream;

pub fn analyze(stream: &TokenStream, config: &ParserConfig, diagnostics: &mut Diagnostics) {
    small_indentation(stream, config.min_indent, diagnostics);
}

fn small_indentation(stream: &TokenStream, min_indent: usize, diagnostics: &mut Diagnostics) {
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
                        &[&width],
                    ));
                }
                indentation += width;
            }
            TokenKind::Dedent => {
                indentation -= width;
                if width <= min_indent {
                    let start = position + indentation;
                    diagnostics.push_warning(Diagnostic::new(
                        Code::RelativeDedentTooSmall,
                        start,
                        start + width,
                        &[&width],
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
    use crate::token_stream::analyze;
    use rstu_config::ParserConfig;
    use rstu_diagnostics::Position;
    use rstu_lexer::tokenize;

    fn tokenize_analyze(input: String) -> Diagnostics {
        let mut diagnostics = Diagnostics::default();
        let token_stream = tokenize(format!("\n\n{input}\n"));
        analyze(&token_stream, &ParserConfig::default(), &mut diagnostics);
        diagnostics
    }

    #[test]
    fn warns_on_changes_at_or_below_threshold_in_both_directions() {
        let input = r#"root
 a
    b
        c
       d
   e
  f"#
        .to_string();
        let diagnostics = tokenize_analyze(input);

        assert_eq!(
            diagnostics
                .warnings
                .iter()
                .map(|warning| {
                    (
                        warning.code,
                        warning.pos_start,
                        warning.pos_end,
                        warning.message.as_str(),
                    )
                })
                .collect::<Vec<_>>(),
            [
                (
                    Code::RelativeIndentTooSmall,
                    Position { line: 2, column: 1 },
                    Position { line: 2, column: 2 },
                    "Small relative indent of 1 chars.",
                ),
                (
                    Code::RelativeDedentTooSmall,
                    Position { line: 5, column: 8 },
                    Position { line: 5, column: 9 },
                    "Small relative dedent of 1 chars.",
                ),
                (
                    Code::RelativeDedentTooSmall,
                    Position { line: 7, column: 3 },
                    Position { line: 7, column: 4 },
                    "Small relative dedent of 1 chars.",
                ),
            ]
        );
    }

    #[test]
    fn dedent_after_blank_line_uses_following_source_line() {
        let diagnostics = tokenize_analyze("root\n  child\n\n next\n".to_owned());
        assert_eq!(diagnostics.warnings.len(), 2);
        let warning = &diagnostics.warnings[0];
        assert_eq!(warning.code, Code::RelativeDedentTooSmall);
        assert_eq!(warning.pos_start, Position { line: 4, column: 2 });
        assert_eq!(warning.pos_end, Position { line: 4, column: 3 });
    }
}
