// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;
use rstu_parser::parse_with_defaults;
use rstu_parser::Code as PE;
#[path = "common/mod.rs"]
mod test_parser;
use test_parser::rst_err;
use test_parser::rst_vs_yaml;

#[rstest]
#[case::d00("doctest_block_00")]
#[case::d01("doctest_block_01")]
#[case::d02("doctest_block_02")]

fn ok_doctest_blocks(#[case] test_case: &str) {
    rst_vs_yaml!("doctest_blocks", test_case);
}

#[rstest]
#[case("text >>> more\n")]
#[case("text\n>>> not a doctest\n")]
fn ok_doctest_marker_without_blank_line_is_paragraph_text(#[case] source: &str) {
    let yaml = rstu_ast::AstNode::to_yaml(
        &parse_with_defaults(source)
            .ast
            .expect("successful parse output has an AST"),
    )
    .unwrap();
    assert!(!yaml.contains("DoctestBlock"), "{yaml}");
}

#[test]
fn ok_doctest_block_at_eof_without_blank_line() {
    let yaml = rstu_ast::AstNode::to_yaml(
        &parse_with_defaults("Text.\n\n>>> 1 + 1\n2")
            .ast
            .expect("successful parse output has an AST"),
    )
    .unwrap();
    assert!(yaml.contains("DoctestBlock"), "{yaml}");
}

#[rstest]
#[case::d03("doctest_block_03", PE::MissingFinalBlankLine)]
fn err_doctest_block(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("doctest_blocks", test_case, expected_error);
}
