// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

/// Source position; columns count Unicode scalar values.
///
/// The parser's synthetic leading blank line is line zero; user input starts on line one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

impl Default for Position {
    fn default() -> Self {
        Self { line: 0, column: 1 }
    }
}

impl Position {
    pub fn advance(self, text: &str) -> Self {
        text.chars().fold(self, |position, character| {
            if character == '\n' {
                Self {
                    line: position.line + 1,
                    column: 1,
                }
            } else {
                Self {
                    column: position.column + 1,
                    ..position
                }
            }
        })
    }
}

impl std::fmt::Display for Position {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "L{} C{}", self.line, self.column)
    }
}
