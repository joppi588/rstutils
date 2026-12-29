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
#[case::v00("various_02")]
fn ok_various(#[case] test_case: &str) {
    rst_vs_yaml!("various", test_case)
}

#[rstest]
#[case::v01("various_01", PE::UnexpectedIndent)] // TODO: #559 Inline markup closing recognition
fn err_various(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("various", test_case, expected_error);
}
