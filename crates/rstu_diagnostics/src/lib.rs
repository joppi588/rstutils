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

macro_rules! diagnostic_catalog {
    (@is_error error) => {
        true
    };
    (@is_error warning) => {
        false
    };
    ($( $severity:ident $variant:ident = $code:literal [$($argument:ident),*] => $message:literal, )+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Code {
            $($variant),+
        }

        impl Code {
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $code),+
                }
            }

            pub const fn is_error(self) -> bool {
                match self {
                    $(Self::$variant => diagnostic_catalog!(@is_error $severity)),+
                }
            }

            fn render_message(self, arguments: &[&dyn std::fmt::Display]) -> String {
                match self {
                    $(Self::$variant => {
                        let [$($argument),*] = arguments else {
                            panic!("invalid message arguments for diagnostic code {}", $code);
                        };
                        format!($message)
                    }),+
                }
            }
        }
    };
}

diagnostic_catalog! {
    error DedentTooSmall = "E001" [expected, found] => "Expected dedent of {expected}, found {found}.",
    error GridTableNotFinished = "E002" [] => "Grid table is missing a final row boundary.",
    error GridTableInvalidLine = "E003" [lexeme] => "Expected a grid line, found {lexeme}.",
    error GridTableCellNotClosed = "E004" [] => "Grid table cell is missing a closing bar.",
    error GridTableCellInconsistentLine = "E005" [] => "Lower cell boundary mixes - and =.",
    error InlineMissingClosing = "E006" [markup] => "Inline markup ({markup}) is not closed.",
    error ListEnd = "E007" [] => "List item is not followed by an indented body or blank line.",
    error ListMarker = "E008" [marker] => "invalid list marker {marker}",
    error ListStyle = "E009" [marker, conflicting_marker] => "List marker {conflicting_marker} conflicts with {marker}.",
    error LiteralBlockInconsistentQuoteMarker = "E010" [found, expected] => "Quoted literal block line starts with {found}, expected {expected}.",
    error LiteralBlockInvalidQuoteMarker = "E011" [marker] => "{marker} is not a valid quoted literal block marker.",
    error LiteralBlockMissingContent = "E012" [] => "Literal block expected after literal marker.",
    error MissingFinalBlankLine = "E013" [entity] => "{entity} is not followed by a blank line.",
    error InvalidOption = "E014" [text] => "Invalid option {text}.",
    error RolePrefixAndPostfix = "E015" [] => "Both role pre- and postfix are not allowed.",
    error RoleReferenceMismatch = "E016" [] => "Role cannot be closed by reference suffix",
    error SectionTitleMissingClosing = "E017" [] => "Section title has no closing underline.",
    error SectionTitleUnbalancedStyle = "E018" [opening_style, closing_style] => "Section underline {closing_style} does not match overline {opening_style}",
    error SimpleTableTooManySeparators = "E019" [] => "Simple table cannot have more than three === horizontal lines.",
    error SimpleTableColumnMismatch = "E020" [] => "Simple table column mismatch.",
    error TargetMissingClosing = "E021" [markup] => "Target ({markup}) is not closed.",
    error TargetHyperlinkMalformed = "E022" [] => "Malformed hyperlink target.",
    error UnexpectedIndent = "E023" [] => "Unexpected indentation",
    error UnexpectedToken = "E024" [context, expected, found] => "{context}: Expected {expected}, found {found}",
    warning RelativeIndentIgnored = "W001" [amount] => "Ignoring relative indent of {amount}",
    warning RelativeDedentIgnored = "W002" [amount] => "Ignoring relative dedent of {amount}",
}

impl std::fmt::Display for Code {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub position: Position,
    pub code: Code,
    pub message: String,
}

impl Diagnostic {
    /// Builds a diagnostic and formats its message from the code's template.
    ///
    /// `arguments` must match the template associated with `code` and are formatted immediately.
    pub fn new(code: Code, position: Position, arguments: &[&dyn std::fmt::Display]) -> Self {
        Self {
            position,
            code,
            message: code.render_message(arguments),
        }
    }
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{}: {}: {}",
            self.position, self.code, self.message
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
    fn diagnostic_displays_position_code_and_message() {
        let diagnostic = Diagnostic::new(
            Code::UnexpectedToken,
            Position { line: 2, column: 4 },
            &[&"table", &"row", &"text"],
        );

        assert_eq!(
            diagnostic.to_string(),
            "L2 C4: E024: table: Expected row, found text"
        );
    }

    #[test]
    fn diagnostic_formats_arguments_of_different_types() {
        let diagnostic = Diagnostic::new(
            Code::UnexpectedToken,
            Position::default(),
            &[&UnexpectedTokenContext::DefinitionList, &"item", &42],
        );

        assert_eq!(
            diagnostic.message,
            "Definition list: Expected item, found 42"
        );
    }

    #[test]
    fn diagnostics_hold_one_error_and_multiple_warnings() {
        let mut diagnostics = Diagnostics::default();
        diagnostics.push_warning(Diagnostic::new(
            Code::RelativeIndentIgnored,
            Position::default(),
            &[&2],
        ));
        diagnostics.set_error(Diagnostic::new(
            Code::UnexpectedIndent,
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
