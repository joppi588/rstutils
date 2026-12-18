// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;
use rstu_ast::{AstNode, NodeClass, NodeRefExt};
use std::path::Path;

#[rstest]
#[case("block_quotes/block_quote_00")]
#[case("block_quotes/block_quote_08")]
#[case("comments/comments_01")]
#[case("comments/comments_02")]
#[case("citations/citations_00")]
#[case("footnotes/auto_numbered_footnotes_00")]
#[case("directives/nested_directive")]
#[case("directives/image_options_and_content")]
#[case("directives/raw_content_unlisted")]
#[case("doctest_blocks/doctest_block_00")]
#[case("inline/inline_variants")]
#[case("inline/markup/emphasis_00")]
#[case("inline/markup/strong_00")]
#[case("inline/markup/literal_00")]
#[case("inline/reference/embedded_uris_00")]
#[case("inline/reference/embedded_aliases_00")]
#[case("inline/reference/substitution_references_00")]
#[case("interpreted/basics_02")]
#[case("interpreted/basics_06")]
#[case("line_blocks/line_block_01")]
#[case("lists/bullet_list/nested_bullet_list")]
#[case("lists/definition_list/definition_00")]
#[case("lists/definition_list/definition_09")]
#[case("lists/enumerated_list/03_different_enumeration_formats")]
#[case("lists/field_list/01_bodies_next_line")]
#[case("lists/field_list/03_multiline_not_lined_up")]
#[case("lists/option_list/06_aliased_options")]
#[case("lists/option_list/08_descriptions_unaligned")]
#[case("literal_blocks/indented_00")]
#[case("literal_blocks/indented_07")]
#[case("literal_blocks/indented_09")]
#[case("literal_blocks/quoted_00")]
#[case("section_headers/section_headers_00")]
#[case("targets/anonymous_targets_04")]
#[case("targets/internal_target/inline_targets_00")]
#[case("targets/targets_07")]
#[case("transitions/transitions_03")]
fn serializes_represented_syntax_exactly(#[case] fixture: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(format!("{fixture}.rst"));
    let input = std::fs::read_to_string(path).unwrap();
    let document = rstu_parser::parse(&input).expect("fixture should parse");
    let output = AstNode::to_rst(&document).expect("AST should serialize");
    assert_eq!(output, input, "{fixture}");
}

#[test]
fn serialization_uses_the_current_ast() {
    let document = rstu_parser::parse("Hello *world*.\n").unwrap();
    let paragraph = document.borrow().children[0].clone();
    let emphasis = paragraph.borrow().children[1].clone();
    emphasis.with_attr("text", "reader");

    assert_eq!(AstNode::to_rst(&document).unwrap(), "Hello *reader*.\n");
}

#[test]
fn serialization_rejects_missing_required_data_and_unexpected_children() {
    let emphasis = AstNode::new_ref(NodeClass::Emphasis);
    let error = AstNode::to_rst(&emphasis).unwrap_err();
    assert!(error.to_string().contains("missing attribute \"text\""));

    emphasis.with_attr("text", "word");
    emphasis.push_child(AstNode::new_ref(NodeClass::PlainText));
    let error = AstNode::to_rst(&emphasis).unwrap_err();
    assert!(error.to_string().contains("unexpected children"));
}

#[test]
fn serialization_keeps_hanging_indent_on_each_continuation() {
    let paragraph = AstNode::new_ref(NodeClass::Paragraph).with_attr("hanging_indent", 3);
    paragraph.push_child(AstNode::new_ref(NodeClass::PlainText).with_attr("text", "a\nb\nc\n"));
    assert_eq!(AstNode::to_rst(&paragraph).unwrap(), "a\n   b\n   c\n");
}

#[test]
fn serialization_preserves_spacing_after_unicode_field_names() {
    let input = ":é: value\n";
    let document = rstu_parser::parse(input).unwrap();
    assert_eq!(AstNode::to_rst(&document).unwrap(), input);
}

#[test]
fn serialization_uses_reference_destination_without_raw_spelling() {
    let reference = AstNode::new_ref(NodeClass::Reference)
        .with_attr("type", "href")
        .with_attr("reftext", "site")
        .with_attr("refuri", "https://example.com");
    assert_eq!(
        AstNode::to_rst(&reference).unwrap(),
        "`site <https://example.com>`_"
    );
}

#[test]
fn serialization_handles_sections_inside_configured_directives() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/nested_parsing/nested_parsing_01.rst");
    let input = std::fs::read_to_string(path).unwrap();
    let mut config = rstu_parser::ParserConfig::default();
    config.rst_directives.push("nested".to_owned());
    let document = rstu_parser::parse_with_config(&input, &config).unwrap();
    assert_eq!(AstNode::to_rst(&document).unwrap(), input);
}
