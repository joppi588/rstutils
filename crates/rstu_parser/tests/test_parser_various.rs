// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;
use rstu_parser::Code as PE;

#[path = "common/mod.rs"]
mod test_parser;
use test_parser::rst_err;
use test_parser::rst_vs_yaml;

#[rstest]
#[case::e01("escaping")]
fn ok_various(#[case] test_case: &str) {
    rst_vs_yaml!("various", test_case)
}
#[rstest]
#[case::sh33("various_01", PE::UnexpectedIndent)] // TODO: #559 Inline markup closing recognition
fn err_section_headers(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("section_headers", test_case, expected_error);
}
