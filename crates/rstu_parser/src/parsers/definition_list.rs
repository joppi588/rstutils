// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use super::block::parse_block;
use super::inline_markup::parse_inline_markup;
use crate::token::{TokenCategory as TC, TokenKind as TK};
use crate::token_stream::TokenStream;
use crate::ParserConfig;
use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_diagnostics::{Code, Diagnostic, UnexpectedTokenContext};

pub(crate) fn is_definition_list_item(stream: &TokenStream) -> bool {
    return stream.kind_at_cursor().is(TC::DEFINITION_LIST)
        && stream.kind_at_nextline() == TK::Indent;
}

pub(crate) fn parse_definition_list(
    stream: &mut TokenStream,
    config: &ParserConfig,
) -> Result<NodeRef, Diagnostic> {
    let list = AstNode::new_ref(NodeClass::DefinitionList);

    while is_definition_list_item(stream) {
        let item = parse_definition_list_item(stream, config)?;
        list.push_child(item);
        if stream.kind_at_cursor() == TK::BlankLine {
            list.push_blank_lines(stream.consume().len());
        }
    }
    if stream.kind_at_cursor() == TK::EoF
        || stream.token_peek_relative(-1).kind == TK::BlankLine
        || stream.kind_at_cursor() == TK::Dedent
    {
        return Ok(list);
    }
    Err(Diagnostic::new(
        Code::MissingFinalBlankLine,
        stream.position_at_cursor(),
        stream.position_at_eol(),
        &[&"Definition list"],
    ))
}

fn parse_definition_list_item(
    stream: &mut TokenStream,
    config: &ParserConfig,
) -> Result<NodeRef, Diagnostic> {
    let item = AstNode::new_ref(NodeClass::DefinitionListItem);
    let mut node_class = NodeClass::Term;
    loop {
        let node = AstNode::new_ref(node_class);
        parse_term_or_classifier(stream, &node)?;
        item.push_child(node);
        node_class = NodeClass::Classifier;

        if stream.kind_at_cursor() == TK::ClassifierSeparator {
            stream.consume();
        } else {
            stream.consume_newline();
            break;
        }
    }

    let definition = AstNode::new_ref(NodeClass::Definition);
    let block = parse_block(stream, config)?;

    definition.push_child(block);
    item.push_child(definition);
    Ok(item)
}

fn is_term_text(kind: TK) -> bool {
    kind.is(&[
        TC::PLAIN,
        &[
            TK::BulletListMarker,
            TK::Field,
            TK::EnumeratedListMarker,
            TK::LiteralBlockMinimized,
        ],
    ]
    .concat())
}

fn parse_term_or_classifier(stream: &mut TokenStream, node: &NodeRef) -> Result<(), Diagnostic> {
    loop {
        let kind = stream.kind_at_cursor();
        if matches!(kind, TK::NewLine | TK::ClassifierSeparator | TK::EoF) {
            break;
        }
        if let Some(inline) = parse_inline_markup(stream)? {
            node.push_child(inline);
            continue;
        }
        if !is_term_text(kind) {
            return Err(Diagnostic::new(
                Code::UnexpectedToken,
                stream.position_at_cursor(),
                stream.position_at_cursor_end(),
                &[
                    &UnexpectedTokenContext::DefinitionList,
                    &"Plain text, bullet list marker, enumerated list marker, field or ::",
                    &kind,
                ],
            ));
        }
        let mut text = String::new();
        while {
            let kind = stream.kind_at_cursor();
            kind != TK::NewLine && is_term_text(kind)
        } {
            text.push_str(&stream.consume().lexeme);
        }
        if !text.is_empty() {
            let plain_text = AstNode::new_ref(NodeClass::PlainText);
            plain_text.with_attr("text", text);
            node.push_child(plain_text);
        }
    }
    Ok(())
}
