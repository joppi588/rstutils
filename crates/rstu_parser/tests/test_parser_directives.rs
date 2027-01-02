// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;
#[path = "common/mod.rs"]
mod test_parser;
use rstu_ast::AstNode;
use rstu_parser::Code as PE;
use rstu_parser::{parse, FieldMode, ParserConfig};
use test_parser::rst_err;
use test_parser::rst_vs_yaml;

#[rstest]
#[case::d00("directives_00")]
#[case::d01("directives_01")]
#[case::d02("directives_02")]
#[case::d03("directives_03")]
#[case::d04("directives_04")]
#[case::d05("directives_05")]
#[case::d06("directives_06")]
#[case::d07("directives_07")]
fn ok_directive(#[case] test_case: &str) {
    rst_vs_yaml!("directives/generic", test_case)
}

#[rstest]
#[case::c00("code_00")]
#[case::c01("code_01")]
#[case::c02("code_02")]
#[case::c04("code_04")]
#[case::c05("code_05")]
#[case::cp00("code_parsing_00")]
#[case::cp01("code_parsing_01")]
#[case::cp02("code_parsing_02")]
#[case::cp04("code_parsing_04")]
#[case::cp05("code_parsing_05")]
fn ok_code(#[case] test_case: &str) {
    rst_vs_yaml!("directives/code", test_case);
}

#[rstest]
#[case::c03("code_03", PE::InvalidValue)]
#[case::cp03("code_parsing_03", PE::InvalidValue)]
fn err_code(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("directives/code", test_case, expected_error);
}

#[rstest]
#[case::i00("image_00")]
fn ok_image(#[case] test_case: &str) {
    rst_vs_yaml!("directives/image", test_case)
}

#[rstest]
#[case::i01("image_01", PE::InvalidValue)]
fn err_image(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("directives/image", test_case, expected_error);
}
