// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;
#[path = "../common/mod.rs"]
mod test_parser;
use test_parser::rst_vs_yaml;

#[rstest]
#[case::d00("directive_00")]
#[case::d00("figure")]
#[case::d01("image_numeric_options")]
#[case::d02("image_options_and_content")]
#[case::d03("nested_directive")]
#[case::d04("note_compound_block")]
#[case::d05("note_simple")]
#[case::d06("note_then_paragraph")]
#[case::d07("raw_content_unlisted")]
fn ok_directive(#[case] test_case: &str) {
    rst_vs_yaml!("directives/generic", test_case)
}
