// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;
use rstu_parser::Code as PE;

#[path = "common/mod.rs"]
mod test_parser;
use test_parser::rst_err;
use test_parser::rst_vs_yaml;

#[test]
fn ok_inline_variants() {
    rst_vs_yaml!("inline", "inline_00")
}

#[rstest]
#[case::e00("emphasis_00")]
#[case::e01("emphasis_01")]
#[case::e02("emphasis_02")]
#[case::e05("emphasis_05")]
#[case::e06("emphasis_06")]
#[case::s00("strong_00")]
#[case::s01("strong_01")]
#[case::s02("strong_02")]
#[case::s04("strong_04")]
#[case::s06("strong_06")]
fn ok_inline_markup(#[case] test_case: &str) {
    rst_vs_yaml!("inline/markup", test_case)
}

#[rstest]
#[case::e03("emphasis_03", PE::EmphasisMissingClosing)]
#[case::e04("emphasis_04", PE::EmphasisMissingClosing)]
#[case::s03("strong_03", PE::StrongMissingClosing)]
#[case::s05("strong_05", PE::StrongMissingClosing)]
fn err_inline_markup(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("inline/markup", test_case, expected_error);
}

#[rstest]
#[case::l00("literal_00")]
#[case::l01("literal_01")]
#[case::l02("literal_02")]
#[case::l03("literal_03")]
#[case::l04("literal_04")]
#[case::l05("literal_05")]
#[case::l06("literal_06")]
#[case::l08("literal_08")]
#[case::l10("literal_10")]
#[case::l11("literal_11")]
#[case::l12("literal_12")]
#[case::l13("literal_13")]
#[case::l14("literal_14")]
fn ok_literal(#[case] test_case: &str) {
    rst_vs_yaml!("inline/markup", test_case)
}

#[rstest]
#[case::l07("literal_07", PE::InlineMissingClosing)]
#[case::l09("literal_09", PE::InlineMissingClosing)]
#[case::l15("literal_15", PE::InlineMissingClosing)]
fn err_literal(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("inline/markup", test_case, expected_error);
}
