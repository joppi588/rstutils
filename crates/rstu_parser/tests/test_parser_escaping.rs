// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;

#[path = "common/mod.rs"]
mod test_parser;
use test_parser::rst_vs_yaml;

#[rstest]
#[case::v00("escaping_00")]
fn ok_various(#[case] test_case: &str) {
    rst_vs_yaml!("escaping", test_case)
}
