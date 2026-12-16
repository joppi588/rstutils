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
#[case::d00("definition_lists_00")]
#[case::d01("definition_lists_01")]
#[case::d05("definition_lists_05")]
#[case::d06("definition_lists_06")]
#[case::d08("definition_lists_08")]
#[case::d09("definition_lists_09")]
#[case::d10("definition_lists_10")]
#[case::d11("definition_lists_11")]
#[case::d13("definition_lists_13")]
#[case::d14("definition_lists_14")]
#[case::d15("definition_lists_15")]
fn ok_definition_lists(#[case] test_case: &str) {
    rst_vs_yaml!("definition_lists", test_case);
}

#[rstest]
#[case::d02("definition_lists_02", PE::UnexpectedToken)]
#[case::d03("definition_lists_03", PE::UnexpectedToken)]
#[case::d04("definition_lists_04", PE::UnexpectedToken)]
#[case::d07("definition_lists_07", PE::UnexpectedToken)]
#[case::d12("definition_lists_12", PE::UnexpectedToken)]
fn err_definition_lists(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("definition_lists", test_case, expected_error);
}
