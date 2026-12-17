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
#[case::s00("simple_tables_00")]
#[case::s01("simple_tables_01")]
#[case::s02("simple_tables_02")]
#[case::s03("simple_tables_03")]
#[case::s04("simple_tables_04")]
#[case::s05("simple_tables_05")]
#[case::s06("simple_tables_06")]
#[case::s07("simple_tables_07")]
#[case::s14("simple_tables_14")]
#[case::s15("simple_tables_15")]
// #[case::s16("simple_tables_16")] // TODO: #525
// #[case::s18("simple_tables_18")]
// #[case::s19("simple_tables_19")]
#[case::s21("simple_tables_21")]
#[case::s22("simple_tables_22")]
fn ok_tables_simple(#[case] test_case: &str) {
    rst_vs_yaml!("tables", test_case);
}

#[rstest]
#[case::g00("grid_tables_00")]
#[case::g01("grid_tables_01")]
#[case::g06("grid_tables_06")]
#[case::g07("grid_tables_07")]
#[case::g08("grid_tables_08")]
#[case::g09("grid_tables_09")]
#[case::g10("grid_tables_10")]
#[case::g11("grid_tables_11")]
#[case::g12("grid_tables_12")]
#[case::g13("grid_tables_13")]
#[case::g14("grid_tables_14")]
#[case::g15("grid_tables_15")]
// #[case::g19("grid_tables_19")]
#[case::g20("grid_tables_20")]
// #[case::g21("grid_tables_21")]
// #[case::g22("grid_tables_22")]
#[case::g23("grid_tables_23")]
fn ok_tables_grid(#[case] test_case: &str) {
    rst_vs_yaml!("tables", test_case);
}

#[rstest]
#[case::g02a("grid_tables_02a", PE::GridTableCellNotClosed)]
#[case::g02b("grid_tables_02b", PE::GridTableCellNotClosed)]
// #[case::g03("grid_tables_03", PE::UnexpectedToken)]
// #[case::g04("grid_tables_04", PE::UnexpectedToken)]
// #[case::g05("grid_tables_05", PE::UnexpectedToken)]
// #[case::g16("grid_tables_16", PE::UnexpectedToken)]
// #[case::g17("grid_tables_17", PE::UnexpectedToken)]
// #[case::g18("grid_tables_18", PE::UnexpectedToken)]
// #[case::s08("simple_tables_08", PE::UnexpectedToken)]
// #[case::s09("simple_tables_09", PE::UnexpectedToken)]
// #[case::s10("simple_tables_10", PE::UnexpectedToken)]
// #[case::s11("simple_tables_11", PE::UnexpectedToken)]
// #[case::s12("simple_tables_12", PE::UnexpectedToken)]
// #[case::s13("simple_tables_13", PE::UnexpectedToken)]
// #[case::s17("simple_tables_17", PE::UnexpectedToken)]
// #[case::s20("simple_tables_20", PE::UnexpectedToken)]
fn err_tables(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("tables", test_case, expected_error);
}
