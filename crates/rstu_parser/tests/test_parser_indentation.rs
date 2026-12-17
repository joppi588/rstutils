// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_parser::{parse_with_defaults, Code, Position};

#[test]
fn former_indent_grace_fixture_reports_real_indentation_changes() {
    let input = include_str!("../../../data/indentation/indent_grace.rst");
    let output = parse_with_defaults(input);

    assert!(output.ast.is_none());
    assert_eq!(
        output.diagnostics.error.as_ref().map(|error| error.code),
        Some(Code::MissingFinalBlankLine)
    );
    assert_eq!(
        output
            .diagnostics
            .warnings
            .iter()
            .map(|warning| (warning.code, warning.pos_start))
            .collect::<Vec<_>>(),
        [
            (
                Code::RelativeIndentTooSmall,
                Position { line: 3, column: 1 }
            ),
            (
                Code::RelativeIndentTooSmall,
                Position { line: 4, column: 2 }
            ),
            (
                Code::RelativeDedentTooSmall,
                Position { line: 8, column: 2 }
            ),
            (
                Code::RelativeDedentTooSmall,
                Position {
                    line: 10,
                    column: 1
                }
            ),
            (
                Code::RelativeIndentTooSmall,
                Position {
                    line: 15,
                    column: 3
                }
            ),
        ]
    );
}
