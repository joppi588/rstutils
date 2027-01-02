// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use regex::Regex;
use std::sync::LazyLock;

static RECOMMENDED_SECTION_CHARS: &str = r##"=-`:.'"~^_*+#"##;
static FIELD_CHARS: &str = r"[:word:]-";
static FIELD_CHARS_EXTRA: &str = r" +\/";
static FOOTNOTE_LABEL: &str = r"(?:[0-9]+|#(?:[\p{L}\p{N}]+(?:[-_.][\p{L}\p{N}]+)*)?|\*)";
static CITATION_LABEL: &str = r"[\p{L}\p{N}]+(?:[-_.][\p{L}\p{N}]+)*";
static ROLE_NAME: &str = r"[\p{L}\p{N}]+(?:[-_+:.][\p{L}\p{N}]+)*";
static SUBSTITUTION_NAME: &str = r"[^ |\n](?:[^|]*[^ |\n])?";
static IANA_URI_SCHEMES: LazyLock<String> = LazyLock::new(|| {
    include_str!("../resources/iana_uri_schemes.txt")
        .lines()
        .filter(|scheme| !scheme.is_empty() && !scheme.starts_with('#'))
        .map(regex::escape)
        .collect::<Vec<_>>()
        .join("|")
});
static INLINE_PRE_CHARS: &str = r#"(?:[\n\s\-:/'"<(\[{]|\p{Ps}|\p{Pi}|\p{Pf}|\p{Pd}|\p{Po})"#;
static INLINE_PRE_CHARS_NO_ASTERISK: &str =
    r#"(?:[\n\s\-:/'"<(\[{]|\p{Ps}|\p{Pi}|\p{Pf}|\p{Pd}|[\p{Po}&&[^*]])"#;
static INLINE_PRE_CHARS_NO_FINAL_QUOTE: &str =
    r#"(?:[\n\s\-:/'"<(\[{]|\p{Ps}|\p{Pi}|\p{Pd}|[\p{Po}&&[^*]])"#;
static INLINE_POST_CHARS: &str =
    r#"(?:[\n\s\-\.,:;!?\\/'")\]}>]|\p{Pe}|\p{Pi}|\p{Pf}|\p{Pd}|\p{Po}|\p{Ps})"#;
static INLINE_POST_CHARS_NO_ASTERISK: &str =
    r#"(?:[\n\s\-\.,:;!?\\/'")\]}>]|\p{Pe}|\p{Pi}|\p{Pf}|\p{Pd}|[\p{Po}&&[^*]]|\p{Ps})"#;

fn enclosed_inline_start_pattern() -> String {
    let starts = [r"\*\*", r"\*", r"``", r"_`", r"`", r"\|"].join("|");
    let starts = format!("(?:{starts})");
    let bracket_pairs = [
        (0x0028, 0x0029),
        (0x003C, 0x003E),
        (0x005B, 0x005D),
        (0x007B, 0x007D),
        (0x0F3A, 0x0F3B),
        (0x0F3C, 0x0F3D),
        (0x169B, 0x169C),
        (0x2045, 0x2046),
        (0x207D, 0x207E),
        (0x208D, 0x208E),
        (0x2308, 0x2309),
        (0x230A, 0x230B),
        (0x2329, 0x232A),
        (0x2768, 0x2769),
        (0x276A, 0x276B),
        (0x276C, 0x276D),
        (0x276E, 0x276F),
        (0x2770, 0x2771),
        (0x2772, 0x2773),
        (0x2774, 0x2775),
        (0x27C5, 0x27C6),
        (0x27E6, 0x27E7),
        (0x27E8, 0x27E9),
        (0x27EA, 0x27EB),
        (0x27EC, 0x27ED),
        (0x27EE, 0x27EF),
        (0x2983, 0x2984),
        (0x2985, 0x2986),
        (0x2987, 0x2988),
        (0x2989, 0x298A),
        (0x298B, 0x298C),
        (0x298D, 0x2990),
        (0x298F, 0x298E),
        (0x2991, 0x2992),
        (0x2993, 0x2994),
        (0x2995, 0x2996),
        (0x2997, 0x2998),
        (0x29D8, 0x29D9),
        (0x29DA, 0x29DB),
        (0x29FC, 0x29FD),
        (0x2E22, 0x2E23),
        (0x2E24, 0x2E25),
        (0x2E26, 0x2E27),
        (0x2E28, 0x2E29),
        (0x2E55, 0x2E56),
        (0x2E57, 0x2E58),
        (0x2E59, 0x2E5A),
        (0x2E5B, 0x2E5C),
        (0x3008, 0x3009),
        (0x300A, 0x300B),
        (0x300C, 0x300D),
        (0x300E, 0x300F),
        (0x3010, 0x3011),
        (0x3014, 0x3015),
        (0x3016, 0x3017),
        (0x3018, 0x3019),
        (0x301A, 0x301B),
        (0xFE59, 0xFE5A),
        (0xFE5B, 0xFE5C),
        (0xFE5D, 0xFE5E),
        (0xFF08, 0xFF09),
        (0xFF3B, 0xFF3D),
        (0xFF5B, 0xFF5D),
        (0xFF5F, 0xFF60),
        (0xFF62, 0xFF63),
    ];
    let bracket_patterns = bracket_pairs
        .iter()
        .map(|(open, close)| format!(r"\x{{{open:X}}}{starts}\x{{{close:X}}}"));
    let quote_chars = [
        '\'', '"', '\u{00AB}', '\u{00BB}', '\u{2039}', '\u{203A}', '\u{2E42}', '\u{FF02}',
        '\u{FF07}',
    ]
    .into_iter()
    .chain('\u{2018}'..='\u{201F}')
    .chain('\u{300C}'..='\u{300F}')
    .chain('\u{301D}'..='\u{301F}')
    .chain('\u{FE41}'..='\u{FE44}')
    .chain(['\u{FF62}', '\u{FF63}'])
    .collect::<Vec<_>>();
    let mut quote_patterns = Vec::new();
    for open in quote_chars.iter().copied() {
        for close in quote_chars.iter().copied() {
            if (open, close) != ('\u{201E}', '\u{2019}')
                && (open, close) != ('\u{00BB}', '\u{2039}')
            {
                quote_patterns.push(format!(
                    r"\x{{{:X}}}{starts}\x{{{:X}}}",
                    open as u32, close as u32
                ));
            }
        }
    }
    let enclosed_patterns = bracket_patterns
        .chain(quote_patterns)
        .collect::<Vec<_>>()
        .join("|");

    format!(r"(?:.|\n)(?:{enclosed_patterns})(?:.|\n)")
}

fn section_separator_pattern() -> String {
    let repetitions = RECOMMENDED_SECTION_CHARS
        .chars()
        .map(|character| format!(r"{}{{3,}}", regex::escape(&character.to_string())))
        .collect::<Vec<_>>()
        .join("|");
    format!(r"\s(?:{repetitions})\n")
}

fn uri_pattern() -> String {
    let uri_chars = r"[A-Za-z0-9._~:/?#\[\]@!$&'()*+,;=%\\\-]";
    let uri_end = r"[A-Za-z0-9/#~_*+%\-]";
    let uri_punctuation = r"[.,:;!?&=+$'()*%-]";
    format!(
        r"[^A-Za-z0-9+.-](?i:(?:{}):(?:{uri_chars}*{uri_end}[\s[:punct:]]|{uri_chars}*{uri_punctuation}>))",
        *IANA_URI_SCHEMES,
    )
}

fn email_pattern() -> &'static str {
    r"[^A-Za-z0-9.!#$%&'*+/=?^_`{|}~-][A-Za-z0-9.!#$%&'*+/=?^_`{|}~-]+@[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?(?:\.[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?)*[\s[:punct:]]"
}

fn enumerated_list_marker_pattern() -> String {
    // The word boundary prevents the otherwise optional Roman numeral from being empty.
    let upper_roman = r"\bM{0,3}(?:CM|CD|D?C{0,3})(?:XC|XL|L?X{0,3})(?:IX|IV|V?I{0,3})";
    let lower_roman = upper_roman.to_ascii_lowercase();
    let value = format!(r"(?:[0-9]{{1,3}}|[A-Z]{{1,2}}|[a-z]{{1,2}}|{upper_roman}|{lower_roman})");
    format!(r"\s(?:(?:#|{value})[.)]|\({value}\))\s")
}

// Option parsing, Lexer:
static OPTION: &str = concat!(
    r"\n(?:",
    r"[\-\+][a-z](?: [a-z]+)?", // short and old GNU (+)
    "|",
    r"\-\-[a-z][a-z0-9]*(?:[\-_][a-z][a-z0-9]*)*(?:[ =][a-z][a-z0-9]*)?", // long
    "|",
    r"/[A-Z]+(?:[ =][a-z]+)?", // DOS
    r")[ ,\n]"
);
// Option parsing, Parser:
// Regexes with match groups are only used in the parser, but not the lexer (performance)
pub static SHORT_OPTIONS_MATCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s?([\-\+][a-z]{1})([ =]?)(.*)$").unwrap());
pub static LONG_OPTIONS_MATCH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s?(\-\-[a-z][a-z0-9]*(?:[\-_][a-z][a-z0-9]*)*)([ =]?)(.*)$").unwrap()
});
pub static DOS_OPTIONS_MATCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s?(/[A-Z]+)([ =]?)([a-z]*)$").unwrap());

macro_rules! compiled_regex {
    ($pattern:expr) => {{
        static RE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(format!(r"^{}", $pattern).as_ref()).unwrap());
        &RE
    }};
}
macro_rules! token_kinds {
    // The marker on a token entry determines which side of the BOL split it belongs to.
    (@except_bol_only [$($included:ident,)*];) => {
        &[ $(TokenKind::$included),* ]
    };
    (@except_bol_only [$($included:ident,)*]; ($kind:ident, $pattern:expr, bol_only) $(, $rest:tt)*) => {
        token_kinds!(@except_bol_only [$($included,)*]; $($rest),*)
    };
    (@except_bol_only [$($included:ident,)*]; ($kind:ident, $pattern:expr) $(, $rest:tt)*) => {
        token_kinds!(@except_bol_only [$($included,)* $kind,]; $($rest),*)
    };
    ($(($kind:ident, $pattern:expr $(, $category:ident)?)),+ $(,)?) => {
        impl TokenCategory {
            pub const ALL: &'static [TokenKind] = &[
                $(TokenKind::$kind),+
            ];
            pub const EXCEPT_BOL_ONLY: &'static [TokenKind] =
                token_kinds!(@except_bol_only []; $(($kind, $pattern $(, $category)?)),+);
        }

        impl TokenKind {
            pub fn regex(self) -> &'static Regex {
                match self {
                    $(TokenKind::$kind => compiled_regex!(format!(r"^{}",$pattern)),)+
                }
            }
        }
    };
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
}

impl Token {
    pub fn new(kind: TokenKind, lexeme: impl Into<String>) -> Self {
        Self {
            kind,
            lexeme: lexeme.into(),
        }
    }

    pub fn indent(width: usize) -> Self {
        Self::new(TokenKind::Indent, crate::spaces(width))
    }

    pub fn dedent(width: usize) -> Self {
        Self::new(TokenKind::Dedent, crate::spaces(width))
    }

    pub fn len(&self) -> usize {
        self.lexeme.len()
    }

    pub fn as_tuple(&self) -> (TokenKind, &str) {
        (self.kind, &self.lexeme)
    }

    pub fn is(&self, kinds: &[TokenKind]) -> bool {
        self.kind.is(kinds)
    }
}

pub struct TokenCategory;

impl TokenCategory {
    pub const BACKQUOTE: &'static [TokenKind] = &[
        TokenKind::HyperlinkReferenceAnonymousEnd,
        TokenKind::BackquoteEnd,
        TokenKind::HyperlinkReferenceEnd,
        TokenKind::RolePostfix,
    ];

    pub const DEFINITION_LIST: &'static [TokenKind] = &[
        TokenKind::BackquoteStart,
        TokenKind::CitationReference,
        TokenKind::EmphasisStart,
        TokenKind::EscapedChar,
        TokenKind::FootnoteReference,
        TokenKind::InlineInternalTargetStart,
        TokenKind::InlineLiteralStart,
        TokenKind::LiteralChar,
        TokenKind::Punctuation,
        TokenKind::HyperLinkReferenceSimpleAnonymous,
        TokenKind::HyperlinkReferenceSimple,
        TokenKind::StrongStart,
        TokenKind::SubstitutionReference,
        TokenKind::Word,
    ];
    pub const EOL: &'static [TokenKind] =
        &[TokenKind::BlankLine, TokenKind::EoF, TokenKind::NewLine];
    pub const GRID_TABLE_CELL_BOUNDARY_LEFT: &'static [TokenKind] = &[
        TokenKind::GTHLineL,
        TokenKind::GTH2LineL,
        TokenKind::GTV,
        TokenKind::LineBlock,
    ];
    pub const INLINE_MARKUP: &'static [TokenKind] = &[
        TokenKind::EmphasisStart,
        TokenKind::InlineLiteralStart,
        TokenKind::StrongStart,
        TokenKind::RolePrefix,
    ];
    pub const INLINE_REFERENCE: &'static [TokenKind] = &[
        TokenKind::CitationReference,
        TokenKind::Email,
        TokenKind::FootnoteReference,
        TokenKind::HyperLinkReferenceSimpleAnonymous,
        TokenKind::HyperlinkReferenceSimple,
        TokenKind::SubstitutionReference,
        TokenKind::HyperlinkSubRef,
        TokenKind::HyperlinkSubRefAnonymous,
        TokenKind::Uri,
    ];

    pub const LITERAL_MODE: &'static [TokenKind] = &[
        TokenKind::InlineLiteralEnd,
        TokenKind::BlankLine, // Exit token if inline literal not closed.
        TokenKind::InlineLiteralContent,
    ];

    pub const PARAGRAPH_END: &'static [TokenKind] = &[
        TokenKind::BlankLine,
        TokenKind::Citation,
        TokenKind::Dedent,
        TokenKind::Directive,
        TokenKind::EoF,
        TokenKind::FootNote,
        TokenKind::GTHLine,
        TokenKind::HyperlinkTarget,
        TokenKind::HyperlinkTargetAnonymous,
        TokenKind::HyperlinkTargetAnonymousShort,
        TokenKind::HyperlinkTargetQuote,
        TokenKind::Indent,
        TokenKind::LineBlock,
        TokenKind::LineBlockBlankLine,
        TokenKind::LiteralBlock,
        TokenKind::LiteralBlockMinimized,
        TokenKind::LiteralBlockPartiallyMinimized,
        TokenKind::Separator,
    ];
    pub const PLAIN: &'static [TokenKind] = &[
        TokenKind::Continuation,
        TokenKind::DoctestStart,
        TokenKind::EnclosedInlineStart,
        TokenKind::EscapedChar,
        TokenKind::LiteralChar,
        TokenKind::NewLine,
        TokenKind::Punctuation,
        TokenKind::Spaces,
        TokenKind::Word,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Attribution,
    BackquoteEnd,
    BackquoteStart,
    BlankLine,
    BulletListMarker,
    Citation,
    CitationReference,
    ClassifierSeparator,
    Continuation,
    Dedent,
    Directive,
    DoctestStart,
    DoubleDot,
    Email,
    EmphasisEnd,
    EmphasisStart,
    EnclosedInlineStart,
    EnumeratedListMarker,
    EoF,
    EscapedChar,
    Field,
    FootNote,
    FootnoteReference,
    HyperlinkReferenceAnonymousEnd,
    HyperlinkReferenceEnd,
    HyperlinkReferenceSimple,
    HyperLinkReferenceSimpleAnonymous,
    HyperlinkSubRef,
    HyperlinkSubRefAnonymous,
    HyperlinkTarget,
    HyperlinkTargetAnonymous,
    HyperlinkTargetAnonymousShort,
    HyperlinkTargetQuote,
    Indent,
    InlineInternalTargetStart,
    InlineLiteralContent,
    InlineLiteralEnd,
    InlineLiteralStart,
    LineBlock,
    LineBlockBlankLine,
    LiteralBlock,
    LiteralBlockMinimized,
    LiteralBlockPartiallyMinimized,
    LiteralChar,
    NewLine,
    Option,
    Punctuation,
    RolePostfix,
    RolePrefix,
    Separator,
    Spaces,
    StrongEnd,
    StrongStart,
    SubstitutionReference,
    GTHLineL,  // Grid table +---- left border
    GTH2LineL, //            +==== left border
    GTHLine,   // Grid table +----
    GTH2Line,  //            +====
    GTV,       //            -+  =+ |
    GTRight,
    SimpleTableLine2,
    SimpleTableLine1,
    Uri,
    Word,
}

impl std::fmt::Display for TokenKind {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

#[rustfmt::skip]
token_kinds!(
        // IMPORTANT:
        // The order of the enum matters, as the first matching token will be picked.
        // Format (name, token regex)
        (Continuation,r"[ \w]\.\.\.(?:.|\n)"),
        (Separator, section_separator_pattern(), bol_only),
        (Attribution, r" (?:—|--|---) +(?:.|\n)"),

        (Indent, r"\n +[^ \n]"),
        (BlankLine, r"\n *\n+(?:.|\n)"),
        (NewLine, r"[^\n]\n(?:.|\n)"),

        (HyperlinkTargetQuote,r"(?:.|\n)\.\. _`[^\s]"),
        (HyperlinkTarget, r"(?:.|\n)\.\. _(?:[^\s_:\n](?:\\.|[^:])*) *:(?:.|\n)"),
        (HyperlinkTargetAnonymous, r"(?:.|\n)\.\. __:(?:.|\n)"),
        (HyperlinkTargetAnonymousShort, r"(?:.|\n)__ (?:.|\n)"),
        (Directive, format!(r"\s\.\.\s(?:\|{0}\|(?:[^\S\r\n]+|[^\S\r\n]*\r?\n[ \t]+))?[\p{{L}}\p{{N}}]+(?:[-_+:.][\p{{L}}\p{{N}}]+)*::\s", SUBSTITUTION_NAME), bol_only),

        (DoctestStart, r"\s>>>\s", bol_only),

        (FootNote, format!(r"(?:.|\n)(?:\.\. \[{0}\])(?:.|\n)", FOOTNOTE_LABEL)),
        (Citation, format!(r"(?:.|\n)(?:\.\. \[{0}\])(?:.|\n)", CITATION_LABEL)),

        // Comments
        (DoubleDot, r"\s\.\. *\s", bol_only),

        (LineBlock,r"\s\| (?:.|\n)",bol_only),
        (LineBlockBlankLine,r"\s\|\n",bol_only),

        // Literal block
        (LiteralBlockMinimized, r"[^\s]::\n"),
        (LiteralBlockPartiallyMinimized, r". ::\n"),
        (LiteralBlock, r"\s::\n", bol_only),

        // Tables
        (GTHLineL, r"\s\+-+\+"),
        (GTH2LineL, r"\s\+=+\+"),
        (GTHLine, r"[\-=]\+-+\+"),
        (GTH2Line, r"[\-=]\+=+\+"),
        (GTV, r"(?:\n\| .| \| .|-\+ .|=\+ .)"), // Left cell boundary at line start is the same as LineBlock
        (GTRight, r"(?: \||-\+|=\+)(?: |\n)"),
        (SimpleTableLine2, r"\n=+(?: +=+)+\n", bol_only),
        (SimpleTableLine1, r"\n-+(?: +-+)+\n", bol_only),

        // Inline
        // Keep recognition order aligned with the spec: strong before emphasis,
        // inline literals and inline internal targets before backquote constructs.
        (StrongStart, format!(r"{0}\*\*[^\s]", INLINE_PRE_CHARS_NO_ASTERISK)),
        (StrongEnd, format!(r"[^\s]\*\*{0}", INLINE_POST_CHARS_NO_ASTERISK)),
        (EmphasisStart, format!(r"(?:{0}\*[^\s]|\p{{Pf}}\*[^\s\p{{Pi}}])", INLINE_PRE_CHARS_NO_FINAL_QUOTE)),
        (EmphasisEnd, format!(r"[^\s]\*{0}", INLINE_POST_CHARS_NO_ASTERISK)),
        (InlineLiteralStart, format!(r"{0}``[^\s]", INLINE_PRE_CHARS)),
        (InlineInternalTargetStart, format!(r"{0}_`[^\s`]", INLINE_PRE_CHARS)),
        (RolePrefix, format!(r"{0}(?::{1}:`)([^\s`])", INLINE_PRE_CHARS, ROLE_NAME)),
        (RolePostfix, format!(r"[^\s](?:`:{0}:){1}", ROLE_NAME, INLINE_POST_CHARS)),

        // Inline references
        (HyperlinkSubRefAnonymous, format!(r"{0}\|{1}\|__{2}", INLINE_PRE_CHARS, SUBSTITUTION_NAME, INLINE_POST_CHARS)),
        (HyperlinkSubRef, format!(r"{0}\|{1}\|_{2}", INLINE_PRE_CHARS, SUBSTITUTION_NAME, INLINE_POST_CHARS)),
        (SubstitutionReference, format!(r"{0}\|{1}\|{2}", INLINE_PRE_CHARS, SUBSTITUTION_NAME, INLINE_POST_CHARS)),

        (FootnoteReference, format!(r"{0}\[{1}\]_{2}", INLINE_PRE_CHARS, FOOTNOTE_LABEL, INLINE_POST_CHARS)),
        (CitationReference, format!(r"{0}\[{1}\]_{2}", INLINE_PRE_CHARS, CITATION_LABEL, INLINE_POST_CHARS)),
        (HyperlinkReferenceAnonymousEnd, format!(r"(?:[^\s]`__|[^\s]__){}", INLINE_POST_CHARS)),
        (HyperlinkReferenceEnd, format!(r"[^\s]`_{}", INLINE_POST_CHARS)),
        (HyperLinkReferenceSimpleAnonymous,format!(r"[\W_][\w&&[^_]]+(?:[-_.:+][\w&&[^_]]+)*__{}", INLINE_POST_CHARS)),
        (HyperlinkReferenceSimple,format!(r"[\W_][\w&&[^_]]+(?:[-_.:+][\w&&[^_]]+)*_{}", INLINE_POST_CHARS)),
        (EnclosedInlineStart, enclosed_inline_start_pattern()),
        (Uri, uri_pattern()),
        (Email, email_pattern()),

        (BackquoteEnd, format!(r"[^\s]`{0}", INLINE_POST_CHARS)),
        (BackquoteStart, format!(r"{0}`[^\s]", INLINE_PRE_CHARS)),

        // Classifiers for definition list (must precede Field: " : x :" would match Field)
        (ClassifierSeparator,r"(?:.|\n)\s+:\s+(?:.|\n)"),

        // Lists
        (Field,format!(r"\s:(?:[{0}{1}&&[^ ]](?:[{0}{1}]*[{0}{1}&&[^ ]])?):\s",FIELD_CHARS,FIELD_CHARS_EXTRA)),
        (EnumeratedListMarker, enumerated_list_marker_pattern()),
        (BulletListMarker, r"\s[\-\+\*•‣⁃](?:\s|\n)"),
        (Option, OPTION, bol_only),

        // Plain text
        (Spaces, r"[^\n] +[^ ]"),
        (Word, r"[^\w][\w&&[^_]]\w*[^\w]"),
        (EscapedChar,r"(?:.|\n)\\.(?:.|\n)"),
        (Punctuation, r"(?:.|\n)[[:punct:]](?:.|\n)"),

        // Special tokens
        (LiteralChar, r"(?:.|\n).(?:.|\n)"),
        (Dedent, r"\b\B"), // never matches, assigned by the lexer
        (EoF, r"\b\B"), // never matches, only assigned by lexer / returned by TokenStream::kind_at
        (InlineLiteralContent, r"(?:.|\n)(?:.|\n)[^`\n]*(`|\n)"),
        (InlineLiteralEnd, format!(r"(?:.|\n)``{0}", INLINE_POST_CHARS)), // used explicitely by the lexer
    );

impl TokenKind {
    pub fn is(self, kinds: &[TokenKind]) -> bool {
        kinds.contains(&self)
    }

    pub fn match_token<'a>(input: &'a str, category: &[TokenKind]) -> Option<(Self, &'a str)> {
        category
            .iter()
            .find_map(|&kind| kind.find_lexeme(input).map(|lexeme| (kind, lexeme)))
    }

    pub(crate) fn find_lexeme(self, input: &str) -> Option<&str> {
        self.regex().find(input).and_then(|matched| {
            let text = matched.as_str();
            let first_len = text.chars().next()?.len_utf8();
            let last_start = text.char_indices().next_back()?.0;
            text.get(first_len..last_start)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Token, TokenCategory as TC, TokenKind as TK, IANA_URI_SCHEMES};
    use rstest::rstest;

    #[rstest]
    #[case("\n>>> x")]
    #[case(" >>> x")]
    #[case("\n>>>\n")]
    fn doctest_start_matches(#[case] input: &str) {
        assert_eq!(TK::DoctestStart.find_lexeme(input), Some(">>>"));
    }

    #[rstest]
    #[case("\n>>>x")]
    #[case("\n>> x")]
    #[case("a>>> x")]
    fn doctest_start_rejects_non_matching_text(#[case] input: &str) {
        assert_eq!(TK::DoctestStart.find_lexeme(input), None);
    }

    #[test]
    fn line_block() {
        assert_eq!(TK::LineBlock.find_lexeme("\n| T"), Some("| "));
        assert_eq!(TK::LineBlockBlankLine.find_lexeme("\n|\n "), Some("|"));
    }

    #[rstest]
    #[case("\n+---+--+\n", TK::GTHLineL, "+---")]
    #[case("\n+===+==+\n", TK::GTH2LineL, "+===")]
    #[case("-+--+\n", TK::GTHLine, "+--")]
    #[case("=+==+\n", TK::GTH2Line, "+==")]
    #[case("\n| x", TK::LineBlock, "| ")]
    #[case("=+ x", TK::GTV, "+ ")]
    #[case("-+ x", TK::GTV, "+ ")]
    #[case("-+\n", TK::GTRight, "+")]
    fn grid_table_boundaries_match1(
        #[case] input: &str,
        #[case] expected_kind: TK,
        #[case] expected_lexeme: &str,
    ) {
        let (kind, lexeme) = TK::match_token(input, TC::ALL).unwrap();
        assert_eq!(kind, expected_kind);
        assert_eq!(lexeme, expected_lexeme);
    }
    #[rstest]
    #[case(" | x", TK::GTV, "| ")]
    fn grid_table_boundaries_match2(
        #[case] input: &str,
        #[case] expected_kind: TK,
        #[case] expected_lexeme: &str,
    ) {
        let (kind, lexeme) = TK::match_token(input, TC::EXCEPT_BOL_ONLY).unwrap();
        assert_eq!(kind, expected_kind);
        assert_eq!(lexeme, expected_lexeme);
    }

    #[rstest]
    #[case("\n+---+\n", TK::GTH2Line)]
    #[case("\n+===+\n", TK::GTHLine)]
    #[case("+---\n", TK::GTRight)]
    fn grid_table_boundaries_reject_mismatched_styles(#[case] input: &str, #[case] kind: TK) {
        assert_eq!(kind.find_lexeme(input), None);
    }

    #[rstest]
    #[case("--")]
    #[case("---")]
    #[case("—")]
    fn attribution_matches_supported_markers(#[case] marker: &str) {
        assert_eq!(
            TK::Attribution.find_lexeme(&format!(" {marker} Holmes")),
            Some(format!("{marker} ")).as_deref()
        );
    }

    #[test]
    fn attribution_rejects_other_dash_sequences() {
        assert_eq!(TK::Attribution.find_lexeme(" - Holmes"), None);
        assert_eq!(TK::Attribution.find_lexeme(" ---- Holmes"), None);
        assert_eq!(TK::Attribution.find_lexeme("word -- Holmes"), None);
    }

    #[test]
    fn backquote_start_rejects_double_backticks() {
        assert_eq!(TK::BackquoteStart.find_lexeme("``"), None);
    }

    #[test]
    fn blank_line_matches_empty() {
        assert_eq!(TK::BlankLine.find_lexeme("\n\n\n"), Some("\n"));
    }

    #[test]
    fn blank_line_matches_whitespace_only() {
        assert_eq!(TK::BlankLine.find_lexeme("\n   \n\n"), Some("   \n"));
    }

    #[test]
    fn blank_line_rejects_non_matching_text() {
        assert_eq!(TK::BlankLine.find_lexeme("text"), None);
    }

    #[test]
    fn bullet_list_marker_matches() {
        assert_eq!(TK::BulletListMarker.find_lexeme("\n- item\n"), Some("-"));
        assert_eq!(TK::BulletListMarker.find_lexeme("\n+ item\n"), Some("+"));
    }

    #[test]
    fn bullet_list_marker_rejects_non_matching_text() {
        assert_eq!(TK::BulletListMarker.find_lexeme("x-y"), None);
    }

    #[test]
    fn directive_matches_supported_syntax() {
        assert_eq!(
            TK::Directive.find_lexeme("\n.. image::\n"),
            Some(".. image::")
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. |name| replace:: text\n"),
            Some(".. |name| replace::")
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. |name surname| replace-text:: text\n"),
            Some(".. |name surname| replace-text::")
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. |symbol|\n   image:: symbol.png\n"),
            Some(".. |symbol|\n   image::")
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. |symbol| image::\n   symbol.png\n"),
            Some(".. |symbol| image::")
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. |symbol| image::   \n   symbol.png\n"),
            Some(".. |symbol| image::")
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. |name\nsurname| replace-text:: text\n"),
            Some(".. |name\nsurname| replace-text::")
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. custom_name+type.v2:: text\n"),
            Some(".. custom_name+type.v2::")
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. domain:directive:: text\n"),
            Some(".. domain:directive::")
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. ImAgE:: text\n"),
            Some(".. ImAgE::")
        );
    }

    #[test]
    fn directive_rejects_unsupported_syntax() {
        assert_eq!(TK::Directive.find_lexeme("\n.. image:\n"), None);
        assert_eq!(
            TK::Directive.find_lexeme("\n.. | name| replace:: text\n"),
            None
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. |name | replace:: text\n"),
            None
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. |\nname| replace:: text\n"),
            None
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. |name\n| replace:: text\n"),
            None
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. |symbol|\nimage:: symbol.png\n"),
            None
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. |symbol|\n\n   image:: symbol.png\n"),
            None
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. |name replace:: text\n"),
            None
        );
        assert_eq!(
            TK::Directive.find_lexeme("\n.. custom--type:: text\n"),
            None
        );
        assert_eq!(TK::Directive.find_lexeme("\n.. -custom:: text\n"), None);
        assert_eq!(TK::Directive.find_lexeme("\n.. custom_:: text\n"), None);
    }

    /// GIVEN named, colon-anonymous, and shorthand anonymous target markers
    /// WHEN the lexer matches the line-start token
    /// THEN it returns the complete marker without consuming surrounding text
    #[rstest]
    #[case("\n.. _target:\n", TK::HyperlinkTarget, ".. _target:")]
    #[case("\n.. _`a: phrase`:\n", TK::HyperlinkTargetQuote, ".. _`")]
    #[case(
        "\n.. _a very long target name,\n   split across lines:\n",
        TK::HyperlinkTarget,
        ".. _a very long target name,\n   split across lines:"
    )]
    #[case(
        "\n.. _`and another,\n   with backquotes`:\n",
        TK::HyperlinkTargetQuote,
        ".. _`"
    )]
    #[case(
        "\n.. __: https://example.org\n",
        TK::HyperlinkTargetAnonymous,
        ".. __:"
    )]
    #[case("\n__ https://example.org\n", TK::HyperlinkTargetAnonymousShort, "__ ")]
    fn hyperlink_target_markers_match_before_generic_explicit_markup(
        #[case] input: &str,
        #[case] expected_kind: TK,
        #[case] expected_lexeme: &str,
    ) {
        let (kind, lexeme) = TK::match_token(input, TC::ALL).unwrap();
        assert_eq!(kind, expected_kind, "{input:?}");
        assert_eq!(lexeme, expected_lexeme, "{input:?}");
    }

    /// GIVEN directive, comment, or non-line-start underscore text
    /// WHEN target tokens are matched
    /// THEN the text is not classified as a hyperlink target
    #[rstest]
    #[case("\n.. image:: file.png\n")]
    #[case("\n.. ordinary comment\n")]
    fn hyperlink_target_markers_reject_nearby_syntax(#[case] input: &str) {
        assert_eq!(TK::HyperlinkTarget.find_lexeme(input), None, "{input:?}");
        assert_eq!(
            TK::HyperlinkTargetAnonymous.find_lexeme(input),
            None,
            "{input:?}"
        );
    }

    #[test]
    fn hyperlink_target_markers_reject_word_suffix() {
        assert_eq!(
            TK::HyperlinkTargetAnonymous.find_lexeme("word__ text"),
            None
        );
    }

    #[test]
    fn double_dot_matches_comment_start() {
        assert_eq!(
            TK::DoubleDot.find_lexeme("\n.. this is a comment\n"),
            Some("..")
        );
    }

    #[test]
    fn double_dot_rejects_non_comment_text() {
        assert_eq!(TK::DoubleDot.find_lexeme("\nwarning...\n"), None);
    }

    #[test]
    fn emphasis_start_and_related_markup_tokens_match_delimiters() {
        assert_eq!(TK::EmphasisStart.find_lexeme(" *x"), Some("*"));
        assert_eq!(TK::EmphasisEnd.find_lexeme("x* "), Some("*"));
        assert_eq!(TK::BackquoteStart.find_lexeme(" `x"), Some("`"));
        assert_eq!(TK::BackquoteEnd.find_lexeme("x` "), Some("`"));
        assert_eq!(TK::InlineLiteralStart.find_lexeme(" ``x"), Some("``"));
        assert_eq!(TK::InlineLiteralEnd.find_lexeme("x`` "), Some("``"));
    }

    #[rstest]
    #[case(" :custom-role:`text", TK::RolePrefix, ":custom-role:`")]
    #[case("x`:custom_role: ", TK::RolePostfix, "`:custom_role:")]
    #[case(" :é+role.v2:`value", TK::RolePrefix, ":é+role.v2:`")]
    fn role_delimiters_match_and_precede_backquote_tokens(
        #[case] input: &str,
        #[case] expected_kind: TK,
        #[case] expected_lexeme: &str,
    ) {
        let (kind, lexeme) = TK::match_token(input, TC::ALL).unwrap();
        assert_eq!(kind, expected_kind, "{input:?}");
        assert_eq!(lexeme, expected_lexeme, "{input:?}");
    }

    #[rstest]
    #[case(" :-role:`text")]
    #[case(" :role-:`text")]
    #[case(" :role--name:`text")]
    #[case(" :role__name:`text")]
    #[case(" :role name:`text")]
    #[case("x`:+role: ")]
    #[case("x`:role.: ")]
    #[case("x`:role..name: ")]
    fn role_delimiters_reject_invalid_role_names(#[case] input: &str) {
        assert_eq!(TK::RolePrefix.find_lexeme(input), None, "{input:?}");
        assert_eq!(TK::RolePostfix.find_lexeme(input), None, "{input:?}");
    }

    /// GIVEN an inline start delimiter immediately enclosed by matching brackets or quotes
    /// WHEN the enclosed-start token is matched
    /// THEN the entire enclosed delimiter is classified as plain text
    #[rstest]
    #[case(" (*) ")]
    #[case(" <**> ")]
    #[case(" [``] ")]
    #[case(" ⁅*⁆ ")]
    #[case(" “*„ ")]
    #[case(" '|' ")]
    fn enclosed_inline_start_matches_matching_pairs(#[case] input: &str) {
        assert!(
            TK::EnclosedInlineStart.find_lexeme(input).is_some(),
            "expected an enclosed start in {input:?}"
        );
    }

    /// GIVEN mismatched brackets or a start not immediately followed by a closer
    /// WHEN the enclosed-start token is matched
    /// THEN it does not claim the text
    #[rstest]
    #[case(" (*] ")]
    #[case(" (*x*) ")]
    #[case(" ( * ) ")]
    #[case(" „*’ ")]
    #[case(" »*‹ ")]
    fn enclosed_inline_start_rejects_mismatches_and_nonadjacent_closers(#[case] input: &str) {
        assert_eq!(
            TK::EnclosedInlineStart.find_lexeme(input),
            None,
            "{input:?}"
        );
    }

    #[test]
    fn enclosed_inline_start_rejection_keeps_ps_quote_emphasis_behavior() {
        assert_eq!(TK::EmphasisStart.find_lexeme("„*’ "), Some("*"));
        assert_eq!(TK::EmphasisEnd.find_lexeme("»*‹ "), Some("*"));
        assert_eq!(TK::EmphasisStart.find_lexeme("»*‹ "), None);
    }

    /// GIVEN emphasis closed by a low quotation mark used as closing punctuation
    /// WHEN the emphasis end token is matched
    /// THEN the delimiter is recognized before following text
    #[test]
    fn emphasis_end_accepts_ps_quote_delimiters() {
        assert_eq!(TK::EmphasisEnd.find_lexeme("x*„ Greek"), Some("*"));
        assert_eq!(TK::EmphasisEnd.find_lexeme("x*‚ Greek"), Some("*"));
    }

    #[test]
    fn emphasis_end_does_not_treat_escaped_asterisk_as_delimiter() {
        assert_eq!(TK::EmphasisEnd.find_lexeme("**\n"), Some("*"));
    }

    // TODO: exclude escaped characters

    #[test]
    fn emphasis_start_rejects_strong_delimiters() {
        assert_eq!(TK::EmphasisStart.find_lexeme("**"), None);
    }

    #[test]
    fn enumerated_list_marker_matches() {
        assert_eq!(
            TK::EnumeratedListMarker.find_lexeme("\n1. item\n"),
            Some("1.")
        );
        assert_eq!(
            TK::EnumeratedListMarker.find_lexeme("\n(A) item\n"),
            Some("(A)")
        );
        assert_eq!(
            TK::EnumeratedListMarker.find_lexeme("\niv) item\n"),
            Some("iv)")
        );
        assert_eq!(
            TK::EnumeratedListMarker.find_lexeme("\n#. item\n"),
            Some("#.")
        );
        assert_eq!(TK::EnumeratedListMarker.find_lexeme("\n#)\n"), Some("#)"));
        assert_eq!(TK::EnumeratedListMarker.find_lexeme("\n1.\n"), Some("1."));
    }

    #[test]
    fn enumerated_list_marker_rejects_non_matching_text() {
        assert_eq!(TK::EnumeratedListMarker.find_lexeme("x1. item"), None);
        assert_eq!(TK::EnumeratedListMarker.find_lexeme("\n1 item\n"), None);
    }

    #[rstest]
    #[case("1")]
    #[case("999")]
    #[case("AB")]
    #[case("ab")]
    #[case("IC")]
    #[case("III")]
    #[case("MMMCMXCIX")]
    #[case("mmmcmxcix")]
    fn enumerated_list_marker_accepts_supported_values(#[case] value: &str) {
        for marker in [
            format!("{value}."),
            format!("{value})"),
            format!("({value})"),
        ] {
            assert_eq!(
                TK::EnumeratedListMarker.find_lexeme(&format!("\n{marker} item")),
                Some(marker.as_str())
            );
        }
    }

    #[rstest]
    #[case("")]
    #[case("1000")]
    #[case("ABC")]
    #[case("abc")]
    #[case("a1")]
    #[case("aB")]
    #[case("iV")]
    #[case("IIII")]
    #[case("MMMM")]
    fn enumerated_list_marker_rejects_unsupported_values(#[case] value: &str) {
        for marker in [
            format!("{value}."),
            format!("{value})"),
            format!("({value})"),
        ] {
            assert_eq!(
                TK::EnumeratedListMarker.find_lexeme(&format!("\n{marker} item")),
                None,
                "{marker}"
            );
        }
    }

    #[test]
    fn field_matches_valid_names() {
        assert_eq!(TK::Field.find_lexeme("\n:field1:\n"), Some(":field1:"));
        assert_eq!(TK::Field.find_lexeme(" :F_2: Some value"), Some(":F_2:"));
        assert_eq!(
            TK::Field.find_lexeme(" :field name: value"),
            Some(":field name:")
        );
        assert_eq!(TK::Field.find_lexeme(" :F_2:Some value"), None);
        assert_eq!(TK::Field.find_lexeme("\n:F$x: "), None);
        assert_eq!(TK::Field.find_lexeme(" : field: value"), None);
        assert_eq!(TK::Field.find_lexeme(" :field : value"), None);
        assert_eq!(
            TK::Field.find_lexeme(" :+field+3: value"),
            Some(":+field+3:")
        );
        assert_eq!(TK::Field.find_lexeme(" :field-2: value"), Some(":field-2:"));
        assert_eq!(TK::Field.find_lexeme(" :-field: value"), Some(":-field:"));
    }

    #[rstest]
    #[case(" [1]_ ", TK::FootnoteReference, "[1]_")]
    #[case(" [#]_ ", TK::FootnoteReference, "[#]_")]
    #[case(" [#label]_ ", TK::FootnoteReference, "[#label]_")]
    #[case(" [*]_ ", TK::FootnoteReference, "[*]_")]
    fn footnote_reference_subtypes_match_and_belong_to_their_categories(
        #[case] input: &str,
        #[case] expected_kind: TK,
        #[case] expected_lexeme: &str,
    ) {
        let (kind, lexeme) = TK::match_token(input, TC::ALL).unwrap();
        assert_eq!(kind, expected_kind);
        assert_eq!(lexeme, expected_lexeme);
        assert!(kind.is(TC::INLINE_REFERENCE));
        assert!(kind.is(TC::DEFINITION_LIST));
    }

    #[test]
    fn other_inline_references_match() {
        assert_eq!(TK::SubstitutionReference.find_lexeme(" |x| "), Some("|x|"));
        assert_eq!(TK::HyperlinkReferenceEnd.find_lexeme("x`_ "), Some("`_"));
        assert_eq!(TK::FootnoteReference.find_lexeme(" [citation]_ "), None);
        assert_eq!(
            TK::CitationReference.find_lexeme(" [citation]_ "),
            Some("[citation]_")
        );
        assert_eq!(
            TK::CitationReference.find_lexeme(" [cit-ation]_ "),
            Some("[cit-ation]_")
        );
        assert_eq!(
            TK::CitationReference.find_lexeme(" [cit.ation]_ "),
            Some("[cit.ation]_")
        );
        assert_eq!(
            TK::HyperlinkReferenceSimple.find_lexeme(" simple_ref_ text"),
            Some("simple_ref_")
        );
        assert_eq!(
            TK::HyperLinkReferenceSimpleAnonymous.find_lexeme("_This__ "),
            Some("This__")
        );
    }

    /// GIVEN an anonymous hyperlink reference ending in double underscores
    /// WHEN its end marker is tokenized
    /// THEN the complete marker is recognized as the anonymous reference token
    #[test]
    fn anonymous_hyperlink_reference_matches_double_underscore_endings() {
        assert_eq!(
            TK::HyperlinkReferenceAnonymousEnd.find_lexeme(">`__ "),
            Some("`__")
        );
        assert_eq!(
            TK::HyperlinkReferenceAnonymousEnd.find_lexeme("e__ "),
            Some("__")
        );
    }

    #[rstest]
    #[case(" http://example.com ", "http://example.com")]
    #[case(
        " http:/one-slash-only.absolute.path ",
        "http:/one-slash-only.absolute.path"
    )]
    #[case(
        " news:comp.infosystems.www.servers.unix ",
        "news:comp.infosystems.www.servers.unix"
    )]
    #[case(" tel:+48-816-555-1212 ", "tel:+48-816-555-1212")]
    #[case(" urn:isbn:0-486-27557-4 ", "urn:isbn:0-486-27557-4")]
    #[case(
        " http://[1080:0:0:0:8:800:200C:417A]/IPv6address.html ",
        "http://[1080:0:0:0:8:800:200C:417A]/IPv6address.html"
    )]
    #[case(
        " http://[3ffe:2a00:100:7031::1] (text)",
        "http://[3ffe:2a00:100:7031::1"
    )]
    #[case(
        " http://example.org/ends-with-dot.>",
        "http://example.org/ends-with-dot."
    )]
    #[case(
        " http://example.org/ends-with-pluses++ ",
        "http://example.org/ends-with-pluses++"
    )]
    fn uri_matches_registered_schemes_and_preserves_uri_forms(
        #[case] input: &str,
        #[case] expected: &str,
    ) {
        assert_eq!(TK::Uri.find_lexeme(input), Some(expected), "{input:?}");
    }

    #[test]
    fn uri_rejects_unregistered_schemes_and_trims_sentence_punctuation() {
        assert_eq!(TK::Uri.find_lexeme(" signal:noise "), None);
        assert_eq!(TK::Uri.find_lexeme(" a:b "), None);
        assert_eq!(
            TK::Uri.find_lexeme(" https://example.com. "),
            Some("https://example.com")
        );
        assert_eq!(
            TK::match_token(" https://example.com ", TC::ALL).map(|(kind, _)| kind),
            Some(TK::Uri)
        );
    }

    #[rstest]
    #[case("http")]
    #[case("ftp")]
    #[case("news")]
    #[case("tel")]
    #[case("urn")]
    #[case("mailto")]
    fn uri_scheme_snapshot_contains_iana_active_schemes_only(#[case] scheme: &str) {
        let schemes = IANA_URI_SCHEMES.split('|').collect::<Vec<_>>();
        assert_eq!(schemes.len(), 108);
        assert!(schemes.contains(&scheme));
    }

    #[test]
    fn uri_scheme_snapshot_excludes_unregistered_and_inactive_schemes() {
        let schemes = IANA_URI_SCHEMES.split('|').collect::<Vec<_>>();
        assert!(schemes.contains(&"fax"));
        assert!(!schemes.contains(&"signal"));
    }

    #[test]
    fn email_matches_bare_addresses_and_excludes_sentence_punctuation() {
        assert_eq!(
            TK::Email.find_lexeme(" someone@somewhere.com. "),
            Some("someone@somewhere.com")
        );
        assert_eq!(
            TK::Email.find_lexeme("(a.question.mark@end?)"),
            Some("a.question.mark@end")
        );
        assert_eq!(TK::Email.find_lexeme(" not-an-email "), None);
        assert_eq!(
            TK::match_token(" someone@somewhere.com ", TC::ALL).map(|(kind, _)| kind),
            Some(TK::Email)
        );
    }

    #[rstest]
    #[case(TK::SubstitutionReference, " |line1\nline2| ", "|line1\nline2|")]
    #[case(TK::HyperlinkSubRef, " |line1\nline2|_ ", "|line1\nline2|_")]
    #[case(TK::HyperlinkSubRefAnonymous, " |line1\nline2|__ ", "|line1\nline2|__")]
    fn substitution_reference_name_requires_non_space_boundaries_and_allows_newlines(
        #[case] kind: TK,
        #[case] input: &str,
        #[case] expected: &str,
    ) {
        assert_eq!(kind.find_lexeme(input), Some(expected));
    }

    #[rstest]
    #[case(TK::SubstitutionReference, " || ")]
    #[case(TK::SubstitutionReference, " | name| ")]
    #[case(TK::SubstitutionReference, " |name | ")]
    #[case(TK::SubstitutionReference, " |\nname| ")]
    #[case(TK::SubstitutionReference, " |name\n| ")]
    #[case(TK::SubstitutionReference, " |na|me| ")]
    #[case(TK::HyperlinkSubRef, " ||_ ")]
    #[case(TK::HyperlinkSubRef, " | name|_ ")]
    #[case(TK::HyperlinkSubRef, " |name |_ ")]
    #[case(TK::HyperlinkSubRef, " |\nname|_ ")]
    #[case(TK::HyperlinkSubRef, " |name\n|_ ")]
    #[case(TK::HyperlinkSubRef, " |na|me|_ ")]
    #[case(TK::HyperlinkSubRefAnonymous, " ||__ ")]
    #[case(TK::HyperlinkSubRefAnonymous, " | name|__ ")]
    #[case(TK::HyperlinkSubRefAnonymous, " |name |__ ")]
    #[case(TK::HyperlinkSubRefAnonymous, " |\nname|__ ")]
    #[case(TK::HyperlinkSubRefAnonymous, " |name\n|__ ")]
    #[case(TK::HyperlinkSubRefAnonymous, " |na|me|__ ")]
    fn substitution_reference_name_rejects_invalid_names(#[case] kind: TK, #[case] input: &str) {
        assert_eq!(kind.find_lexeme(input), None, "{input:?}");
    }

    /// GIVEN citation labels with valid and invalid punctuation
    /// WHEN explicit citation markers are tokenized
    /// THEN only simple reference-name labels match
    #[test]
    fn citation_definition_label_matches_simple_reference_names() {
        assert_eq!(
            TK::Citation.find_lexeme(" .. [GVR-2001.foo_bar] body"),
            Some(".. [GVR-2001.foo_bar]")
        );
        assert_eq!(TK::Citation.find_lexeme(" .. [bad--label] body"), None);
        assert_eq!(TK::Citation.find_lexeme(" .. [two words] body"), None);
    }

    #[test]
    fn indent_and_dedent_constructors_create_space_tokens() {
        assert_eq!(Token::indent(3), Token::new(TK::Indent, "   "));
        assert_eq!(Token::dedent(2), Token::new(TK::Dedent, "  "));
    }

    #[test]
    fn indent_matches() {
        assert_eq!(TK::Indent.find_lexeme("\n    W"), Some("    "));
    }

    #[test]
    fn indent_rejects_non_indented_text() {
        assert_eq!(TK::Indent.find_lexeme("abc"), None);
    }

    #[test]
    fn kind_is_matches_category_membership() {
        assert!(TK::StrongStart.is(TC::INLINE_MARKUP));
        assert!(TK::Word.is(TC::PLAIN));
        assert!(TK::Punctuation.is(TC::PLAIN));
        assert!(!TK::Separator.is(TC::PLAIN));
    }

    #[test]
    fn literal_block_matches() {
        assert_eq!(TK::LiteralBlockMinimized.find_lexeme("e::\nt"), Some("::"));
    }

    #[test]
    fn literal_block_rejects_non_matching_text() {
        assert_eq!(TK::LiteralBlockMinimized.find_lexeme("e:\n"), None);
    }

    #[test]
    fn match_token_uses_centralized_token_list() {
        let (kind, lexeme) = TK::match_token("\nHello\n", TC::ALL).unwrap();

        assert_eq!(kind, TK::Word);
        assert_eq!(lexeme, "Hello");
    }

    /// GIVEN an option followed by a new line
    /// WHEN the option token is matched
    /// THEN only the option on that line is returned
    #[test]
    fn option_does_not_consume_the_next_line() {
        assert_eq!(
            TK::Option.find_lexeme("\n--option\nempty item\n"),
            Some("--option")
        );
    }

    /// GIVEN a long option with digits in its name and argument
    /// WHEN the option token is matched
    /// THEN the complete option is returned
    #[test]
    fn option_matches_long_alphanumeric_name_and_argument() {
        assert_eq!(
            TK::Option.find_lexeme("\n--long1=arg1\n"),
            Some("--long1=arg1")
        );
    }

    #[test]
    fn option_matches_old_gnu_style() {
        assert_eq!(TK::Option.find_lexeme("\n+a  "), Some("+a"));
        assert_eq!(TK::Option.find_lexeme("\n+b file  "), Some("+b file"));
        assert_eq!(TK::Option.find_lexeme("\n+1 "), None);
    }

    #[test]
    fn punctuation_matches_ascii_non_alphanumeric() {
        assert_eq!(TK::Punctuation.find_lexeme("x,x"), Some(","));
        assert_eq!(TK::Punctuation.find_lexeme("x!x"), Some("!"));
        assert_eq!(TK::Punctuation.find_lexeme("x_x"), Some("_"));
    }

    #[test]
    fn punctuation_rejects_alphanumeric() {
        assert_eq!(TK::Punctuation.find_lexeme("xax"), None);
        assert_eq!(TK::Punctuation.find_lexeme("x1x"), None);
    }

    #[test]
    fn separator_matches() {
        assert_eq!(TK::Separator.find_lexeme("\n====\n"), Some("===="));
        assert_eq!(TK::Separator.find_lexeme("\n===\n"), Some("==="));
        assert_eq!(TK::Separator.find_lexeme("\n==a=\n"), None);
        assert_eq!(TK::Separator.find_lexeme("\n==\n"), None);
        assert_eq!(TK::Separator.find_lexeme("\n=*=*=*=\n"), None);
    }

    #[test]
    fn spaces_matches() {
        assert_eq!(TK::Spaces.find_lexeme("x   x"), Some("   "));
    }

    #[test]
    fn spaces_rejects_non_matching_text() {
        assert_eq!(TK::Spaces.find_lexeme("xabcx"), None);
    }

    #[test]
    fn strong_start_and_end_match() {
        assert_eq!(TK::StrongStart.find_lexeme(" **x"), Some("**"));
        assert_eq!(TK::StrongEnd.find_lexeme("x** "), Some("**"));
        assert_eq!(TK::StrongStart.find_lexeme("*"), None);
        assert_eq!(TK::StrongEnd.find_lexeme("*"), None);
    }

    #[test]
    fn table_horizontal_matches() {
        assert_eq!(
            TK::SimpleTableLine2.find_lexeme("\n==== =====\n"),
            Some("==== =====")
        );
    }

    #[test]
    fn table_horizontal_rejects_non_matching_text() {
        assert_eq!(TK::SimpleTableLine2.find_lexeme("\n========\n"), None);
    }

    /// GIVEN a token with a multibyte lexeme
    /// WHEN its length is queried
    /// THEN the byte length is returned
    #[test]
    fn token_len_returns_lexeme_byte_length() {
        let token = Token::new(TK::Word, "é");

        assert_eq!(token.len(), 2);
    }

    #[test]
    fn word_matches_alphanumeric_and_underscore() {
        assert_eq!(TK::Word.find_lexeme(" alpha_123 "), Some("alpha_123"));
    }

    #[test]
    fn word_matches_with_newline_boundary() {
        assert_eq!(TK::Word.find_lexeme("\nalpha_123\n"), Some("alpha_123"));
    }

    #[test]
    fn word_rejects_non_word_chars() {
        assert_eq!(TK::Word.find_lexeme("---\n***"), None);
        assert_eq!(TK::Word.find_lexeme(" _alpha "), None);
    }
}
