// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;

#[path = "common/mod.rs"]
mod test_parser;
use test_parser::rst_vs_yaml;

#[rstest]
#[case::c00("indent_grace")]
fn ok_citations(#[case] test_case: &str) {
    rst_vs_yaml!("indentation", test_case);
}
