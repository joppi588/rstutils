// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;
// use rstu_parser::Code as PE;

#[path = "common/mod.rs"]
mod test_parser;
// use test_parser::rst_err;
use test_parser::rst_vs_yaml;

#[rstest]
#[case::d00("directive_00")]
#[case::d03("directive_01")]
#[case::d00("figure")]
#[case::d01("image_numeric_options")]
#[case::d02("image_options_and_content")]
#[case::d04("note_compound_block")]
#[case::d05("note_simple")]
#[case::d06("note_then_paragraph")]
#[case::d07("raw_content_unlisted")]
fn ok_directive(#[case] test_case: &str) {
    rst_vs_yaml!("directives/generic", test_case)
}

#[rstest]
#[case::c00("code_00")]
#[case::c01("code_01")]
#[case::c02("code_02")]
#[case::c03("code_03")]
#[case::c04("code_04")]
#[case::c04("code_05")]
#[case::cp00("code_parsing_00")]
#[case::cp01("code_parsing_01")]
#[case::cp02("code_parsing_02")]
#[case::cp03("code_parsing_03")]
#[case::cp04("code_parsing_04")]
#[case::cp05("code_parsing_05")]
fn ok_code(#[case] test_case: &str) {
    rst_vs_yaml!("directives/code", test_case);
}

// #[rstest]
// fn err_code(#[case] test_case: &str, #[case] expected_error: PE) {
//     rst_err!("directives/code", test_case, expected_error);
// }
