// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

extern crate self as rstu_parser;

macro_rules! space {
    ($width:expr) => {
        " ".repeat($width)
    };
}

pub mod lexer;
mod parsers;
#[cfg(test)]
#[path = "../tests/common/mod.rs"]
pub mod test_common;
use std::cell::RefCell;
use std::rc::Rc;

use parsers::block_quote::parse_block_quote;
use parsers::comments::parse_comment;
use parsers::definition_list::{is_definition_list_item, parse_definition_list};
use parsers::directives::parse_directive;
use parsers::doctest_block::parse_doctest_block;
use parsers::footnote_citation::{parse_citation, parse_footnote};
use parsers::line_block::parse_line_block;
use parsers::lists::{
    parse_bullet_list, parse_enumerated_list, parse_field_list, parse_option_list,
};
use parsers::literal_block::parse_literal_block;
use parsers::paragraph::parse_paragraph;
use parsers::section::parse_section_header;
use parsers::tables::{parse_grid_table, parse_simple_table};
use parsers::targets::parse_hyperlink_target;
use parsers::transition::parse_transition;
use parsers::with_hanging_indent;
pub mod token;
pub mod token_stream;

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
pub use rstu_config::{Config, ParserConfig};
pub use rstu_diagnostics::{Code, Diagnostic, Diagnostics, Position};

use crate::lexer::tokenize;
use crate::token::{TokenCategory as TC, TokenKind as TK};
use rstu_diagnostics::UnexpectedTokenContext;
use token_stream::TokenStream;

const TAB_WIDTH: usize = 8;

fn preprocess_input(input: &str) -> String {
    let mut output = String::with_capacity(input.len() + 1);

    for line in input.split_inclusive('\n') {
        let (content, ending) = match line.strip_suffix('\n') {
            Some(content) => match content.strip_suffix('\r') {
                Some(content) => (content, "\r\n"),
                None => (content, "\n"),
            },
            None => (line, ""),
        };
        let mut expanded = String::with_capacity(content.len());
        let mut column = 0;
        for character in content.chars() {
            if character == '\t' {
                let width = TAB_WIDTH - column % TAB_WIDTH;
                expanded.push_str(&space!(width));
                column += width;
            } else {
                expanded.push(character);
                column += 1;
            }
        }
        output.push_str(expanded.trim_end_matches(' '));
        output.push_str(ending);
    }

    if !output.ends_with('\n') {
        output.push('\n');
    }
    output
}

/// The result of parsing, with no AST when a fatal diagnostic occurred.
pub struct ParseOutput {
    /// The complete AST on success; absent after a fatal parse error.
    pub ast: Option<NodeRef>,
    /// Fatal error, if any, and all warnings emitted before parsing stopped.
    pub diagnostics: Diagnostics,
}

/// Parses an RST document with the default configuration.
pub fn parse_with_defaults(input: &str) -> ParseOutput {
    parse(input, &ParserConfig::default())
}

/// Parses an RST document with explicit configuration.
pub fn parse(input: &str, config: &ParserConfig) -> ParseOutput {
    let input = preprocess_input(input);
    let mut diagnostics = Diagnostics::default();
    let mut stream = tokenize(&input, config, &mut diagnostics);
    let doc = AstNode::new_ref(NodeClass::Document);

    if let Err(error) = parse_body_element(&mut stream, &doc.clone(), config) {
        diagnostics.set_error(error);
        return ParseOutput {
            ast: None,
            diagnostics,
        };
    }

    doc.prune_leading_blankline();
    ParseOutput {
        ast: Some(doc),
        diagnostics,
    }
}

pub fn parse_body_element(
    stream: &mut TokenStream,
    current_parent: &Rc<RefCell<AstNode>>,
    config: &ParserConfig,
) -> Result<(), Diagnostic> {
    let mut current_parent = current_parent.clone();
    loop {
        match (stream.kind_at_cursor(), stream.kind_at_nextline()) {
            (TK::EoF | TK::Dedent, _) => {
                break;
            }
            (TK::Indent, _) => {
                let pos = stream.position_at_cursor();
                return Err(Diagnostic::new(
                    Code::UnexpectedIndent,
                    pos,
                    stream.position_at_cursor_end(),
                    &[],
                ));
            }
            (TK::GTHLineL, _) => {
                let table = parse_grid_table(stream)?;
                current_parent.push_child(table);
            }
            (TK::SimpleTableLine2, _) => {
                let table = parse_simple_table(stream)?;
                current_parent.push_child(table);
            }
            (TK::BlankLine, TK::Separator) => {
                current_parent.push_blank_lines(stream.consume().len());

                if matches!(stream.kind_at_nextline(), TK::BlankLine | TK::EoF) {
                    let transition = parse_transition(stream)?;
                    current_parent.push_child(transition);
                }
                // else: do section parsing in next iteration.
            }
            (TK::Separator, _) | (_, TK::Separator) => {
                let section = parse_section_header(stream)?;
                current_parent.push_section_ref(section.clone());
                current_parent = section;
            }
            (TK::BulletListMarker, _) => {
                let bullet_list = parse_bullet_list(stream, config)?;
                current_parent.push_child(bullet_list);
            }
            (
                TK::HyperlinkTarget
                | TK::HyperlinkTargetAnonymous
                | TK::HyperlinkTargetAnonymousShort
                | TK::HyperlinkTargetQuote,
                _,
            ) => {
                let target = parse_hyperlink_target(stream)?;
                current_parent.push_child(target);
            }
            (TK::Directive, _) => {
                let directive = parse_directive(stream, config)?;
                current_parent.push_child(directive);
            }

            (TK::DoctestStart, _) => {
                let doctest_block = parse_doctest_block(stream)?;
                current_parent.push_child(doctest_block);
            }

            (TK::FootNote, _) => {
                let footnote = parse_footnote(stream)?;
                current_parent.push_child(footnote);
            }

            (TK::Citation, _) => {
                let citation = parse_citation(stream)?;
                current_parent.push_child(citation);
            }

            (TK::DoubleDot, _) => {
                let comment = parse_comment(stream)?;
                current_parent.push_child(comment);
            }

            (TK::Field, _) => {
                let field_list = parse_field_list(stream, config)?;
                current_parent.push_child(field_list);
            }

            (TK::EnumeratedListMarker, _) => {
                let enumerated_list = parse_enumerated_list(stream, config)?;
                current_parent.push_child(enumerated_list);
            }

            _ if is_definition_list_item(stream) => {
                let definition_list = parse_definition_list(stream, config)?;
                current_parent.push_child(definition_list);
            }

            (TK::Option, _)
                if matches!(
                    stream.kind_at_nextline(),
                    TK::BlankLine | TK::Option | TK::Indent | TK::EoF
                ) =>
            {
                let option_list = parse_option_list(stream, config)?;
                current_parent.push_child(option_list);
            }

            (
                TK::LiteralBlock | TK::LiteralBlockMinimized | TK::LiteralBlockPartiallyMinimized,
                _,
            ) => {
                let literal_block = parse_literal_block(stream)?;
                current_parent.push_child(literal_block);
            }

            (TK::LineBlock | TK::LineBlockBlankLine, _) => {
                let line_block = parse_line_block(stream, 0)?;
                current_parent.push_child(line_block);
            }

            (TK::BlankLine, _) if stream.kind_at_nextline() == TK::Indent => {
                let block_quote = parse_block_quote(stream, config)?;
                current_parent.push_child(block_quote);
            }
            (TK::BlankLine, _) => {
                current_parent.push_blank_lines(stream.consume().len());
            }
            (TK::Attribution, _) => {
                let attribution = AstNode::new_ref(NodeClass::Attribution);
                attribution.with_attr("marker", stream.consume().lexeme);
                let paragraph = with_hanging_indent(stream, parse_paragraph)?;
                attribution.push_child(paragraph);
                current_parent.push_child(attribution);
            }
            (kind, _) if kind.is(TC::PARAGRAPH_END) => {
                let pos = stream.position_at_cursor();
                return Err(Diagnostic::new(
                    Code::UnexpectedToken,
                    pos,
                    stream.position_at_cursor_end(),
                    &[&UnexpectedTokenContext::Dispatcher, &"Some content.", &kind],
                ));
            }
            _ => {
                let paragraph = parse_paragraph(stream)?;
                current_parent.push_child(paragraph);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        parse, parse_with_defaults, preprocess_input, Code, NodeRef, ParseOutput, ParserConfig,
    };
    use crate::token_stream::Position;
    use rstu_ast::AstNode;

    fn ast(output: ParseOutput) -> NodeRef {
        assert!(output.diagnostics.error.is_none());
        assert!(output.diagnostics.warnings.is_empty());
        output.ast.expect("successful parse output has an AST")
    }

    /// GIVEN tabs at different columns, including after a Unicode character
    /// WHEN the input is preprocessed
    /// THEN tabs expand to the next eight-column stop
    #[test]
    fn preprocess_input_expands_tabs_at_column_stops() {
        assert_eq!(
            preprocess_input("\tindent\na\tb\t\u{e9}\tx"),
            "        indent\na       b       \u{e9}       x\n"
        );
    }

    /// GIVEN trailing spaces, tabs, and blank lines with mixed line endings
    /// WHEN the input is preprocessed
    /// THEN trailing spaces are removed and line endings are preserved
    #[test]
    fn preprocess_input_trims_line_ends() {
        assert_eq!(
            preprocess_input("  text  \t\r\n \t\n\nlast  "),
            "  text\r\n\n\nlast\n"
        );
    }

    /// GIVEN empty input and input with existing final newlines
    /// WHEN the input is preprocessed
    /// THEN it ends in a newline without adding extra blank lines
    #[test]
    fn preprocess_input_ensures_final_newline() {
        assert_eq!(preprocess_input(""), "\n");
        assert_eq!(preprocess_input("text\n\n"), "text\n\n");
        assert_eq!(preprocess_input("text"), "text\n");
    }

    /// GIVEN a document containing tabs and trailing spaces
    /// WHEN it is parsed through either entry point
    /// THEN its AST matches the explicitly normalized document
    #[test]
    fn parse_preprocesses_input() {
        let input = "Paragraph\ttext  \n\n\tIndented text\t";
        let normalized = "Paragraph       text\n\n        Indented text\n";
        let expected = AstNode::to_yaml(&ast(parse_with_defaults(normalized))).unwrap();

        assert_eq!(
            AstNode::to_yaml(&ast(parse_with_defaults(input))).unwrap(),
            expected
        );
        assert_eq!(
            AstNode::to_yaml(&ast(parse(input, &ParserConfig::default()))).unwrap(),
            expected
        );
    }

    /// GIVEN a literal block with tabs and trailing spaces
    /// WHEN it is parsed
    /// THEN its AST contains the normalized literal content
    #[test]
    fn parse_preprocesses_literal_block() {
        let input = "Example::\n\n\tfoo\tbar  \n";
        let normalized = "Example::\n\n        foo     bar\n";
        assert_eq!(
            AstNode::to_yaml(&ast(parse_with_defaults(input))).unwrap(),
            AstNode::to_yaml(&ast(parse_with_defaults(normalized))).unwrap()
        );
    }

    /// GIVEN an unclosed inline expression after a tab
    /// WHEN it is parsed
    /// THEN the error position uses the normalized column
    #[test]
    fn parse_preprocesses_error_positions() {
        let output = parse_with_defaults("a\t`unclosed");

        assert!(output.ast.is_none());
        let error = output
            .diagnostics
            .error
            .expect("unclosed inline markup produces a diagnostic");
        assert_eq!(error.code, Code::InlineMissingClosing);
        assert_eq!(error.pos_start, Position { line: 1, column: 9 });
        assert_eq!(
            error.pos_end,
            Position {
                line: 1,
                column: 18
            }
        );
    }

    #[test]
    fn parse_failure_preserves_earlier_lexer_warnings() {
        let config = ParserConfig {
            indent_grace: 1,
            ..ParserConfig::default()
        };
        let output = parse("paragraph\n `unclosed", &config);

        assert!(output.ast.is_none());
        assert_eq!(
            output.diagnostics.error.as_ref().map(|error| error.code),
            Some(Code::InlineMissingClosing)
        );
        assert_eq!(
            output.diagnostics.warnings[0].code,
            Code::RelativeIndentIgnored
        );
    }
}
