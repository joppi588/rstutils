// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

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

            pub(crate) fn render_message(self, arguments: &[&dyn std::fmt::Display]) -> String {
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
    error LiteralBlockInvalidQuoteMarker = "E011" [marker] => "Expected a valid quoted literal block marker (\">\") or an indentation, found \"{marker}\".",
    error LiteralBlockMissingContent = "E012" [] => "Literal block expected (indented or >).",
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
    error UnexpectedToken = "E024" [context, expected, found] => "({context}) Expected {expected}, found {found}",
    error StrongMissingClosing = "E025" [] => "Inline markup (strong, **) is not closed.",
    error EmphasisMissingClosing = "E026" [] => "Inline markup (emphasis, *) is not closed.",
    error InvalidNumber = "E027" [text] => "Invalid number \"{text}\".",
    error InvalidPixel = "E028" [text] => "Invalid pixel value \"{text}\"; expected a positive integer followed by px.",
    warning RelativeIndentTooSmall = "W001" [amount] => "Small relative indent of {amount} chars.",
    warning RelativeDedentTooSmall = "W002" [amount] => "Small relative dedent of {amount} chars.",
    warning TargetUriFallback = "W003" [] => "Could not parse the target URI normally; the resulting URI may be incorrect.",
}
