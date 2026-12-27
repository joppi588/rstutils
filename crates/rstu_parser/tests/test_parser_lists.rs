// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;
use rstu_parser::Code as PE;
use rstu_parser::{FieldUnit, ParserConfig};

#[path = "common/mod.rs"]
mod test_parser;
use test_parser::rst_err;
use test_parser::rst_vs_yaml;
#[rstest]
#[case::b00("bullet_00")]
#[case::b01("bullet_01")]
#[case::b02("bullet_02")]
#[case::b03("bullet_03")]
#[case::b04("bullet_04")]
#[case::b07("bullet_07")]
#[case::b09("bullet_09")]
#[case("bullet_list")]
#[case("compact_bullet_list")]
#[case("nested_bullet_list")]
fn ok_bullet_list(#[case] test_case: &str) {
    rst_vs_yaml!("lists/bullet_list", test_case)
}

#[rstest]
#[case::b05("bullet_05", PE::ListStyle)]
#[case::b06("bullet_06", PE::ListEnd)]
#[case::b08("bullet_08", PE::ListEnd)]
fn err_bullet_list(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("lists/bullet_list", test_case, expected_error);
}

#[rstest]
#[case::d00("definition_00")]
#[case::d01("definition_01")]
#[case::d03("definition_03")]
#[case::d05("definition_05")]
#[case::d06("definition_06")]
#[case::d08("definition_08")]
#[case::d09("definition_09")]
#[case::d10("definition_10")]
#[case::d11("definition_11")]
#[case::d13("definition_13")]
#[case::d14("definition_14")]
#[case::d15("definition_15")]
#[case::d17("definition_17")]
#[case::d18("definition_18")]
fn ok_definition_list(#[case] test_case: &str) {
    rst_vs_yaml!("lists/definition_list", test_case);
}

#[rstest]
#[case::d02("definition_02", PE::MissingFinalBlankLine)]
#[case::d04("definition_04", PE::UnexpectedIndent)]
#[case::d07("definition_07", PE::MissingFinalBlankLine)]
#[case::d12("definition_12", PE::InlineMissingClosing)]
fn err_definition_list(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("lists/definition_list", test_case, expected_error);
}

#[rstest]
#[case::e00("enumerated_00")]
#[case::e01("enumerated_01")]
#[case::e07("enumerated_07")]
#[case::e09("enumerated_09")]
#[case::e10("enumerated_10")]
#[case::e11("enumerated_11")]
#[case::e12("enumerated_12")]
#[case::e15("enumerated_15")]
#[case::e16("enumerated_16")]
#[case::e17("enumerated_17")]
#[case::e18("enumerated_18")]
#[case::e19("enumerated_19")]
#[case::e22("enumerated_22")]

fn ok_enumerated_list(#[case] test_case: &str) {
    rst_vs_yaml!("lists/enumerated_list", test_case)
}

#[rstest]
#[case::e02("enumerated_02", PE::ListEnd)]
#[case::e14("14_unindented_enumerated_continuation", PE::ListEnd)]
#[case::e20("enumerated_20", PE::ListEnd)]
fn err_enumerated_list(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("lists/enumerated_list", test_case, expected_error);
}

// TODO: Activate tests
// NOT IMPLEMENTED: Docutils emits system messages for ordinal validation.
// #[case::e03("todo/enumerated_03")]
// #[case::e04("todo/enumerated_04")]
// #[case::e05("todo/enumerated_05")]
// NOT IMPLEMENTED: Roman numeral validation and recovery differ.
// #[case::e08("todo/enumerated_08")]
// NOT IMPLEMENTED: Docutils recovers misaligned continuation lines as warnings/block quotes.
// #[case::e14("todo/enumerated_14")]
// NOT IMPLEMENTED: Non-breaking-space handling is not supported by the current lexer.
// #[case::e13("todo/enumerated_13")]
// #[case::e21("todo/enumerated_21")]
// #[case::e06("todo/enumerated_06")]

#[rstest]
#[case::f01("field_list_01")]
#[case::f02("field_list_02")]
#[case::f03("field_list_03")]
#[case::f04("field_list_04")]
#[case::f05("field_list_05")]
#[case::f06("field_list_06")]
#[case::f07("field_list_07")]
#[case::f08("field_list_08")]
#[case::f09("field_list_09")]
#[case::f12("field_list_12")]
// TODO: NOT IMPLEMENTED:
// #[case::f12("field_list_12")]
// #[case::f13("field_list_13")]
// #[case::f14("field_list_14")]
// #[case::f15("field_list_15")]
// #[case::f16("field_list_16")]
// #[case::f17("field_list_17")]
fn ok_field_list(#[case] test_case: &str) {
    let config = ParserConfig {
        free_field_units: [
            ("Author".into(), FieldUnit::Rst),
            ("Authors".into(), FieldUnit::Rst),
            ("Version".into(), FieldUnit::Rst),
            ("Date".into(), FieldUnit::Rst),
            ("Parameter i".into(), FieldUnit::Rst),
            ("Parameter i j k".into(), FieldUnit::Rst),
            ("Abstract".into(), FieldUnit::Rst),
            ("Day".into(), FieldUnit::Rst),
            ("Time".into(), FieldUnit::Rst),
            ("field1".into(), FieldUnit::Rst),
            ("field2".into(), FieldUnit::Rst),
            ("field3".into(), FieldUnit::Rst),
            ("field4".into(), FieldUnit::Rst),
            ("field5".into(), FieldUnit::Rst),
            ("field6".into(), FieldUnit::Rst),
            ("field7".into(), FieldUnit::Rst),
            ("field8".into(), FieldUnit::Rst),
            ("field9".into(), FieldUnit::Rst),
            ("field_9".into(), FieldUnit::Rst),
            ("field_10".into(), FieldUnit::Rst),
            ("long_field_name".into(), FieldUnit::Rst),
            ("field_2".into(), FieldUnit::Rst),
            ("field_1".into(), FieldUnit::Rst),
            ("url".into(), FieldUnit::Rst),
            ("script".into(), FieldUnit::Rst),
            ("code_reference".into(), FieldUnit::Rst),
            ("json".into(), FieldUnit::Rst),
            ("field-2".into(), FieldUnit::Rst),
            ("+field+3".into(), FieldUnit::Rst),
        ]
        .into(),
        ..ParserConfig::default()
    };
    rst_vs_yaml!("lists/field_list", test_case, &config);
}

#[rstest]
#[case::f10("field_list_10", PE::ListEnd)]
#[case::f11("field_list_11", PE::ListEnd)]
fn err_field_list(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("lists/field_list", test_case, expected_error);
}

#[rstest]
#[case::o01("01_short_options")]
#[case::o02("02_long_options")]
#[case::o03("03_old_gnu_options")]
#[case::o04("04_vms_dos_options")]
#[case::o05("05_mixed_options")]
#[case::o06("06_aliased_options")]
#[case::o07("07_descriptions_aligned")]
#[case::o08("08_descriptions_unaligned")]
#[case::o09("09_descriptions_next_line")]
#[case::o10("10_multiple_body_elements")]
#[case::o11("11_empty_item_no_blank")]
#[case::o12("12_argument_delimiters")]
// #[case::o13("13_edge_cases")] // TODO: Separate into errors and warnings (-> linter)
// #[case::o14("14_complex_arguments")]
// TODO: Lexer currently panics on the Unicode arrow in this paragraph.
// #[case::o15("15_incorrect_syntax")]
fn ok_option_list(#[case] test_case: &str) {
    rst_vs_yaml!("lists/option_list", test_case)
}
