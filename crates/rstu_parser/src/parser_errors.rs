// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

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

#[cfg(test)]
mod tests {
    use super::UnexpectedTokenContext;

    #[test]
    fn unexpected_token_context_displays_parser_labels() {
        let contexts = [
            (UnexpectedTokenContext::Comment, "Comment"),
            (UnexpectedTokenContext::DefinitionList, "Definition list"),
            (UnexpectedTokenContext::Dispatcher, "Dispatcher"),
            (UnexpectedTokenContext::Footnote, "Footnote"),
            (UnexpectedTokenContext::HangingIndent, "Hanging Indent"),
            (UnexpectedTokenContext::LineBlock, "Line block"),
            (UnexpectedTokenContext::Target, "Target"),
        ];

        for (context, expected) in contexts {
            assert_eq!(context.to_string(), expected);
        }
    }
}
