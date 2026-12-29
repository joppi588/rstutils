// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use crate::token::{Token, TokenCategory as TC, TokenKind as TK};
use crate::token_stream::{Position, TokenStream};

pub mod token;
pub mod token_stream;

pub fn spaces(width: usize) -> String {
    " ".repeat(width)
}

pub fn tokenize(mut input: String) -> TokenStream {
    let mut tokens = TokenStream::new(Vec::new());
    let mut last_token_kind = TK::BlankLine;
    let mut current_indent = 0;
    let mut position = Position::default();
    let mut index: usize = 1; // point at second \n
    let mut last_char_bytes: usize = 1; // \n

    while index < input.len() - 1 {
        let sub_str = &input[index - last_char_bytes..];

        let (token_kind, lexeme) = (match last_token_kind {
            TK::BlankLine | TK::NewLine | TK::Indent => TK::match_token(sub_str, TC::ALL),
            TK::InlineLiteralContent | TK::InlineLiteralStart => {
                // Literal mode
                TK::match_token(sub_str, &[TK::InlineLiteralEnd, TK::BlankLine]).or_else(|| {
                    let first_char_len = sub_str[last_char_bytes..].chars().next()?.len_utf8();
                    Some((
                        TK::InlineLiteralContent,
                        &sub_str[last_char_bytes..last_char_bytes + first_char_len],
                    ))
                })
            }
            _ => TK::match_token(sub_str, TC::EXCEPT_BOL_ONLY),
        })
        .unwrap_or_else(|| panic!("No token matched input: {sub_str:?}"));

        last_char_bytes = lexeme
            .chars()
            .next_back()
            .expect("lexeme is not empty")
            .len_utf8();

        let new_token = Token::new(token_kind, lexeme);
        match (token_kind, last_token_kind) {
            (TK::BlankLine, _) => tokens.push(new_token, position),
            (TK::Indent, _) => {
                let new_indent = lexeme.len();

                if new_indent > current_indent {
                    let indent_token = Token::indent(new_indent - current_indent);
                    tokens.push(indent_token, position);
                } else if new_indent < current_indent {
                    let dedent_token = Token::dedent(current_indent - new_indent);
                    if last_token_kind == TK::BlankLine {
                        tokens.insert_at_w_position(tokens.len() - 1, dedent_token, position);
                    } else {
                        tokens.push(dedent_token, position);
                    }
                }
                current_indent = new_indent;
            }

            (_, TK::NewLine) => {
                // Not indented
                if current_indent > 0 {
                    let dedent_token = Token::dedent(current_indent);
                    tokens.push(dedent_token, position);
                }
                current_indent = 0;
                tokens.push(new_token, position);
            }
            (_, TK::BlankLine) => {
                // Not indented, insert dedent before blankline
                if current_indent > 0 {
                    let dedent_token = Token::dedent(current_indent);
                    tokens.insert_at_w_position(tokens.len() - 1, dedent_token, position);
                }
                current_indent = 0;
                tokens.push(new_token, position);
            }

            _ => tokens.push(new_token, position),
        }

        last_token_kind = token_kind;
        index += lexeme.len();
        position = position.advance(lexeme);
        if token_kind == TK::EscapedChar {
            // Mark the context for the next token as "escaped character"
            input.replace_range(index - last_char_bytes..index, &r"\\\\"[..last_char_bytes]);
            last_char_bytes = 1;
        }
    }
    if current_indent > 0 {
        tokens.push(Token::dedent(current_indent), position);
    };
    tokens.push(Token::new(TK::EoF, ""), position);
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token_stream::TokenStream;
    use rstest::rstest;

    #[rstest]
    #[case("*")]
    #[case("é")]
    #[case("€")]
    #[case("🦀")]
    fn escaped_character_does_not_serve_as_inline_end_context(#[case] escaped: &str) {
        let input = format!("\n\n\\{escaped}* word\n\n");
        let stream = tokenize(input);
        assert_eq!(
            stream.tokens(),
            TokenStream::from_pairs(&[
                (TK::BlankLine, "\n"),
                (TK::EscapedChar, &format!("\\{escaped}")),
                (TK::EmphasisEnd, "*"),
                (TK::Spaces, " "),
                (TK::Word, "word"),
                (TK::NewLine, "\n"),
                (TK::EoF, ""),
            ])
            .tokens()
        );
        assert_eq!(stream.position_at(2), Position { line: 1, column: 3 });
        assert_eq!(stream.position_at(4), Position { line: 1, column: 5 });
    }

    #[test]
    fn adjacent_escapes_preserve_original_lexemes_and_positions() {
        let stream = tokenize("\n\n\\é\\*word\n\n".to_string());
        assert_eq!(
            stream.tokens(),
            TokenStream::from_pairs(&[
                (TK::BlankLine, "\n"),
                (TK::EscapedChar, "\\é"),
                (TK::EscapedChar, "\\*"),
                (TK::Word, "word"),
                (TK::NewLine, "\n"),
                (TK::EoF, ""),
            ])
            .tokens()
        );
        assert_eq!(stream.position_at(2), Position { line: 1, column: 3 });
        assert_eq!(stream.position_at(3), Position { line: 1, column: 5 });
    }

    #[test]
    fn tokenize_spaces_words() {
        let input = "Hello World\n".to_string();
        let expected = TokenStream::from_pairs(&[
            (TK::BlankLine, "\n"),
            (TK::Word, "Hello"),
            (TK::Spaces, " "),
            (TK::Word, "World"),
            (TK::NewLine, "\n"),
            (TK::EoF, ""),
        ]);

        assert_eq!(
            tokenize(format!("\n\n{input}\n")).tokens(),
            expected.tokens()
        );
    }

    #[test]
    fn tokenize_option_no_newline() {
        // GIVEN A string with and option like structure
        // WHEN parsed
        // THEN the Option token does not eat the newline
        let input = "--option\nempty item\n".to_string();
        let expected = TokenStream::from_pairs(&[
            (TK::BlankLine, "\n"),
            (TK::Option, "--option"),
            (TK::NewLine, "\n"),
            (TK::Word, "empty"),
            (TK::Spaces, " "),
            (TK::Word, "item"),
            (TK::NewLine, "\n"),
            (TK::EoF, ""),
        ]);

        assert_eq!(
            tokenize(format!("\n\n{input}\n")).tokens(),
            expected.tokens()
        );
    }

    #[test]
    fn tokenize_treats_unmatched_input_as_literal_string() {
        let input = "abc\x07def\n".to_string();
        let expected = TokenStream::from_pairs(&[
            (TK::BlankLine, "\n"),
            (TK::Word, "abc"),
            (TK::LiteralChar, "\x07"),
            (TK::Word, "def"),
            (TK::NewLine, "\n"),
            (TK::EoF, ""),
        ]);

        assert_eq!(
            tokenize(format!("\n\n{input}\n")).tokens(),
            expected.tokens()
        );
    }

    #[test]
    fn tokenize_grid_table_boundaries() {
        let tokens = tokenize("\n\n+---+---+\n| a | b |\n+===+===+\n\n".to_string());
        let boundary_kinds = tokens
            .tokens()
            .iter()
            .map(|token| token.kind)
            .collect::<Vec<_>>();

        assert_eq!(
            boundary_kinds,
            [
                TK::BlankLine,
                TK::GTHLineL,
                TK::GTHLine,
                TK::GTRight,
                TK::NewLine,
                TK::LineBlock,
                TK::Word,
                TK::Spaces,
                TK::GTV,
                TK::Word,
                TK::Spaces,
                TK::GTRight,
                TK::NewLine,
                TK::GTH2LineL,
                TK::GTH2Line,
                TK::GTRight,
                TK::NewLine,
                TK::EoF,
            ]
        );
    }

    #[test]
    fn tokenize_converts_indents_to_relative_indents_and_dedents() {
        let input = "line_1\n    nested\n  dedented\n".to_string();
        let expected = TokenStream::from_pairs(&[
            (TK::BlankLine, "\n"),
            (TK::Word, "line_1"),
            (TK::NewLine, "\n"),
            (TK::Indent, "    "),
            (TK::Word, "nested"),
            (TK::NewLine, "\n"),
            (TK::Dedent, "  "),
            (TK::Word, "dedented"),
            (TK::NewLine, "\n"),
            (TK::Dedent, "  "),
            (TK::EoF, ""),
        ]);

        assert_eq!(
            tokenize(format!("\n\n{input}\n")).tokens(),
            expected.tokens()
        );
    }

    #[test]
    fn tokenize_emits_dedent_when_indented_block_returns_to_zero_indent() {
        let input = "line_1\n    nested\nplain\n".to_string();
        let expected = TokenStream::from_pairs(&[
            (TK::BlankLine, "\n"),
            (TK::Word, "line_1"),
            (TK::NewLine, "\n"),
            (TK::Indent, "    "),
            (TK::Word, "nested"),
            (TK::NewLine, "\n"),
            (TK::Dedent, "    "),
            (TK::Word, "plain"),
            (TK::NewLine, "\n"),
            (TK::EoF, ""),
        ]);

        assert_eq!(
            tokenize(format!("\n\n{input}\n")).tokens(),
            expected.tokens()
        );
    }

    fn located(input: String) -> Vec<(TK, usize, usize)> {
        let stream = tokenize(format!("\n\n{input}\n"));
        stream
            .tokens()
            .iter()
            .enumerate()
            .map(|(index, token)| {
                let position = stream.position_at(index);
                (token.kind, position.line, position.column)
            })
            .collect()
    }

    /// GIVEN a tab and a multibyte character in one line
    /// WHEN the source is tokenized
    /// THEN columns count characters, with a tab as one column
    #[test]
    fn tokenize_counts_columns_in_characters() {
        assert_eq!(
            located("A\t\u{e9}lan\n".to_string()),
            [
                (TK::BlankLine, 0, 1),
                (TK::Word, 1, 1),
                (TK::LiteralChar, 1, 2),
                (TK::Word, 1, 3),
                (TK::NewLine, 1, 7),
                (TK::EoF, 2, 1),
            ]
        );
    }

    /// GIVEN empty input
    /// WHEN the source is tokenized
    /// THEN EoF is at line 1, column 1
    #[test]
    fn tokenize_empty_input_positions_eof_at_start() {
        assert_eq!(
            located("".to_string()),
            [(TK::BlankLine, 0, 1), (TK::EoF, 1, 1)]
        );
    }

    /// GIVEN an indented line followed by an unindented one
    /// WHEN the source is tokenized
    /// THEN indent, dedent and following tokens carry their source positions
    #[test]
    fn tokenize_positions_indent_and_dedent() {
        assert_eq!(
            located("one\n    two\nthree\n".to_string()),
            [
                (TK::BlankLine, 0, 1),
                (TK::Word, 1, 1),
                (TK::NewLine, 1, 4),
                (TK::Indent, 2, 1),
                (TK::Word, 2, 5),
                (TK::NewLine, 2, 8),
                (TK::Dedent, 3, 1),
                (TK::Word, 3, 1),
                (TK::NewLine, 3, 6),
                (TK::EoF, 4, 1),
            ]
        );
    }

    /// GIVEN an indentation reduced to a smaller nonzero width
    /// WHEN the source is tokenized
    /// THEN the next word's column includes the consumed whitespace
    #[test]
    fn tokenize_counts_reduced_indentation_in_columns() {
        let tokens = located("root\n    nested\n  reduced\n".to_string());

        assert!(tokens.contains(&(TK::Word, 3, 3)));
    }
}
