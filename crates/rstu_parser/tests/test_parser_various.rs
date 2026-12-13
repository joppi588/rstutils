// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;

#[path = "common/mod.rs"]
mod test_parser;
use test_parser::rst_vs_yaml;
#[rstest]
#[case::e01("escaping")]
#[case::v01("various_01")]

fn ok_various(#[case] test_case: &str) {
    rst_vs_yaml!("various", test_case)
}
