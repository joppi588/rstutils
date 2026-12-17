// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

mod catalog;

pub use catalog::Code;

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

impl std::ops::Add<usize> for Position {
    type Output = Self;

    fn add(self, rhs: usize) -> Self::Output {
        Self {
            column: self.column + rhs,
            ..self
        }
    }
}

impl std::fmt::Display for Position {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "L{}C{}", self.line, self.column)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnexpectedTokenContext {
    Comment,
    DefinitionList,
    Dispatcher,
    Footnote,
    HangingIndent,
    LineBlock,
    Target,
}

impl std::fmt::Display for UnexpectedTokenContext {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Comment => "Comment",
            Self::DefinitionList => "Definition list",
            Self::Dispatcher => "Dispatcher",
            Self::Footnote => "Footnote",
            Self::HangingIndent => "Hanging Indent",
            Self::LineBlock => "Line block",
            Self::Target => "Target",
        })
    }
}

impl std::fmt::Display for Code {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub pos_start: Position,
    pub pos_end: Position,
    pub code: Code,
    pub message: String,
}

impl Diagnostic {
    /// Builds a diagnostic and formats its message from the code's template.
    ///
    /// `arguments` must match the template associated with `code` and are formatted immediately.
    pub fn new(
        code: Code,
        pos_start: Position,
        pos_end: Position,
        arguments: &[&dyn std::fmt::Display],
    ) -> Self {
        Self {
            pos_start,
            pos_end,
            code,
            message: code.render_message(arguments),
        }
    }
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{}-{}: {}: {}",
            self.pos_start, self.pos_end, self.code, self.message
        )
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diagnostics {
    /// The first fatal parser error, if parsing stopped early.
    pub error: Option<Diagnostic>,
    /// Non-fatal diagnostics collected before parsing completed or stopped.
    pub warnings: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn set_error(&mut self, error: Diagnostic) {
        assert!(error.code.is_error(), "error field requires an error code");
        self.error = Some(error);
    }

    pub fn push_warning(&mut self, warning: Diagnostic) {
        assert!(
            !warning.code.is_error(),
            "warning list requires a warning code"
        );
        self.warnings.push(warning);
    }
}

#[cfg(test)]
mod tests {
    use super::{Code, Diagnostic, Diagnostics, Position, UnexpectedTokenContext};

    #[test]
    fn adding_to_position_advances_column() {
        let position = Position { line: 2, column: 4 };

        assert_eq!(position + 2, Position { line: 2, column: 6 });
    }

    #[test]
    fn diagnostic_displays_position_code_and_message() {
        let diagnostic = Diagnostic::new(
            Code::UnexpectedToken,
            Position { line: 2, column: 4 },
            Position { line: 2, column: 6 },
            &[&UnexpectedTokenContext::Comment, &"row", &"text"],
        );

        assert_eq!(
            diagnostic.to_string(),
            "L2C4-L2C6: E024: (Comment) Expected row, found text"
        );
    }

    #[test]
    fn diagnostic_formats_arguments_of_different_types() {
        let diagnostic = Diagnostic::new(
            Code::UnexpectedToken,
            Position::default(),
            Position::default(),
            &[&UnexpectedTokenContext::DefinitionList, &"item", &42],
        );

        assert_eq!(
            diagnostic.message,
            "(Definition list) Expected item, found 42"
        );
    }

    #[test]
    fn diagnostics_hold_one_error_and_multiple_warnings() {
        let mut diagnostics = Diagnostics::default();
        diagnostics.push_warning(Diagnostic::new(
            Code::RelativeIndentTooSmall,
            Position::default(),
            Position::default(),
            &[&2, &2],
        ));
        diagnostics.set_error(Diagnostic::new(
            Code::UnexpectedIndent,
            Position::default(),
            Position::default(),
            &[],
        ));

        assert_eq!(diagnostics.warnings.len(), 1);
        assert_eq!(
            diagnostics.error.as_ref().unwrap().code,
            Code::UnexpectedIndent
        );
    }
}
