// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;
#[path = "common/mod.rs"]
mod test_parser;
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
    rst_vs_yaml!("directives", test_case)
}
