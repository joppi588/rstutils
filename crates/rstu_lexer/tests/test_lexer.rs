// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_diagnostics::Position;
use rstu_lexer::token::{Token, TokenKind as TK};
use rstu_lexer::token_stream::TokenStream;
use rstu_lexer::tokenize;
use std::fs;
use std::path::Path;

#[test]
fn tokenize_ok_mixed_lorem_ipsum_file() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/various/various_02.rst");
    let contents = fs::read_to_string(path).expect("failed to read mixed lorem ipsum test file");

    let expected = TokenStream::from_pairs(&[
        (TK::BlankLine, "\n"),
        (TK::Word, "Lorem"),
        (TK::Spaces, " "),
        (TK::Word, "Ipsum"),
        (TK::Spaces, " "),
        (TK::Word, "Heading"),
        (TK::NewLine, "\n"),
        (TK::Separator, "==================="),
        (TK::NewLine, "\n"),
        (TK::BlankLine, "\n"),
        (TK::Directive, ".. note::"),
        (TK::NewLine, "\n"),
        (TK::Indent, "   "),
        (TK::Word, "Lorem"),
        (TK::Spaces, " "),
        (TK::Word, "ipsum"),
        (TK::Spaces, " "),
        (TK::Word, "dolor"),
        (TK::Spaces, " "),
        (TK::Word, "sit"),
        (TK::Spaces, " "),
        (TK::Word, "amet"),
        (TK::Punctuation, ","),
        (TK::Spaces, " "),
        (TK::Word, "consectetur"),
        (TK::Spaces, " "),
        (TK::Word, "adipiscing"),
        (TK::Spaces, " "),
        (TK::Word, "elit"),
        (TK::Punctuation, "."),
        (TK::NewLine, "\n"),
        (TK::Word, "Vivamus"),
        (TK::Spaces, " "),
        (TK::Word, "lacinia"),
        (TK::Spaces, " "),
        (TK::Word, "odio"),
        (TK::Spaces, " "),
        (TK::Word, "vitae"),
        (TK::Spaces, " "),
        (TK::Word, "vestibulum"),
        (TK::Spaces, " "),
        (TK::Word, "vestibulum"),
        (TK::Punctuation, "."),
        (TK::NewLine, "\n"),
        (TK::Word, "Cras"),
        (TK::Spaces, " "),
        (TK::Word, "venenatis"),
        (TK::Spaces, " "),
        (TK::Word, "euismod"),
        (TK::Spaces, " "),
        (TK::Word, "malesuada"),
        (TK::Punctuation, "."),
        (TK::NewLine, "\n"),
        (TK::Dedent, "   "),
        (TK::BlankLine, "\n"),
        (TK::DoubleDot, ".."),
        (TK::Spaces, " "),
        (TK::Word, "comment"),
        (TK::NewLine, "\n"),
        (TK::BlankLine, "\n"),
        (TK::StrongStart, "**"),
        (TK::Word, "end"),
        (TK::Spaces, " "),
        (TK::Word, "of"),
        (TK::Spaces, " "),
        (TK::Word, "file"),
        (TK::StrongEnd, "**"),
        (TK::NewLine, "\n"),
        (TK::EoF, ""),
    ]);

    assert_eq!(
        tokenize(format!("\n\n{contents}\n")).tokens(),
        expected.tokens()
    );
}

#[test]
fn tokenize_ok_indentation() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/indentation/indentation_03.rst");
    let contents = fs::read_to_string(path).expect("failed to read test file");

    let expected = TokenStream::from_pairs(&[
        (TK::BlankLine, "\n"),
        (TK::Word, "First"),
        (TK::Spaces, " "),
        (TK::Word, "line"),
        (TK::NewLine, "\n"),
        (TK::Indent, "  "),
        (TK::Word, "Indented1"),
        (TK::NewLine, "\n"),
        (TK::BlankLine, "\n"),
        (TK::Word, "Still"),
        (TK::Spaces, " "),
        (TK::Word, "Indented"),
        (TK::NewLine, "\n"),
        (TK::Dedent, "  "),
        (TK::BlankLine, "\n"),
        (TK::Word, "Dedented1"),
        (TK::Punctuation, "."),
        (TK::NewLine, "\n"),
        (TK::Indent, "  "),
        (TK::Word, "Indented2"),
        (TK::NewLine, "\n"),
        (TK::Dedent, "  "),
        (TK::Word, "Dedented2"),
        (TK::NewLine, "\n"),
        (TK::EoF, ""),
    ]);

    assert_eq!(
        tokenize(format!("\n\n{contents}\n")).tokens(),
        expected.tokens()
    );
}

#[test]
fn tokenize_ok_indentation_2blanklines() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/indentation/indentation_02.rst");
    let contents = fs::read_to_string(path).expect("failed to read test file");

    let expected = TokenStream::from_pairs(&[
        (TK::BlankLine, "\n"),
        (TK::Word, "First_line"),
        (TK::NewLine, "\n"),
        (TK::Indent, "  "),
        (TK::Word, "Indented"),
        (TK::NewLine, "\n"),
        (TK::BlankLine, "\n\n"),
        (TK::Word, "Still"),
        (TK::Spaces, " "),
        (TK::Word, "Indented"),
        (TK::NewLine, "\n"),
        (TK::Dedent, "  "),
        (TK::Word, "Dedented"),
        (TK::NewLine, "\n"),
        (TK::EoF, ""),
    ]);

    assert_eq!(
        tokenize(format!("\n\n{contents}\n")).tokens(),
        expected.tokens()
    );
}

// GIVEN Dedent following two blank lines:
//    indented
//
//
// dedented
// WHEN Tokens are extracted
// THEN Dedent is placed before the blank line, position points after the blank line.
#[test]
fn tokenize_dedent_position() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/indentation/indentation_00.rst");
    let contents = fs::read_to_string(path).expect("failed to read test file");

    let token_stream = tokenize(format!("\n\n{contents}\n"));
    let expected_stream = TokenStream::new(
        [
            ((0, 1), TK::BlankLine, "\n"),
            ((1, 1), TK::Indent, "   "),
            ((1, 4), TK::Word, "indented"),
            ((1, 12), TK::NewLine, "\n"),
            ((4, 1), TK::Dedent, " "),
            ((2, 1), TK::BlankLine, "\n\n"),
            ((4, 3), TK::Word, "dedented1"),
            ((4, 12), TK::NewLine, "\n"),
            ((6, 1), TK::Dedent, "  "),
            ((5, 1), TK::BlankLine, "\n"),
            ((6, 1), TK::Word, "dedented2"),
            ((6, 10), TK::NewLine, "\n"),
            ((7, 1), TK::EoF, ""),
        ]
        .iter()
        .map(|(pos, kind, lexeme)| {
            (
                Token::new(*kind, *lexeme),
                Position {
                    line: pos.0,
                    column: pos.1,
                },
            )
        })
        .collect(),
    );
    assert_eq!(token_stream, expected_stream);
}

#[test]
fn tokenize_punctuation_bullet_list() {
    let contents = "\n:Authors: - Me\n".to_owned();

    let expected = TokenStream::from_pairs(&[
        (TK::BlankLine, "\n\n"),
        (TK::Field, ":Authors:"),
        (TK::Spaces, " "),
        (TK::BulletListMarker, "-"),
        (TK::Spaces, " "),
        (TK::Word, "Me"),
        (TK::NewLine, "\n"),
        (TK::EoF, ""),
    ]);

    assert_eq!(
        tokenize(format!("\n\n{contents}\n")).tokens(),
        expected.tokens()
    );
}

#[test]
fn tokenize_block_quote_attribution_marker() {
    let contents = "Block quote.\n    -- Sherlock Holmes\n".to_owned();

    let expected = TokenStream::from_pairs(&[
        (TK::BlankLine, "\n"),
        (TK::Word, "Block"),
        (TK::Spaces, " "),
        (TK::Word, "quote"),
        (TK::Punctuation, "."),
        (TK::NewLine, "\n"),
        (TK::Indent, "    "),
        (TK::Attribution, "-- "),
        (TK::Word, "Sherlock"),
        (TK::Spaces, " "),
        (TK::Word, "Holmes"),
        (TK::NewLine, "\n"),
        (TK::Dedent, "    "),
        (TK::EoF, ""),
    ]);

    assert_eq!(
        tokenize(format!("\n\n{contents}\n")).tokens(),
        expected.tokens()
    );
}
