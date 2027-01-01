// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;
#[path = "common/mod.rs"]
mod test_parser;
use rstu_ast::AstNode;
use rstu_parser::Code as PE;
use rstu_parser::{parse, FieldMode, ParserConfig};
use test_parser::rst_err;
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
    rst_vs_yaml!("directives/generic", test_case)
}

#[rstest]
#[case::c00("code_00")]
#[case::c01("code_01")]
#[case::c02("code_02")]
#[case::c04("code_04")]
#[case::c05("code_05")]
#[case::cp00("code_parsing_00")]
#[case::cp01("code_parsing_01")]
#[case::cp02("code_parsing_02")]
#[case::cp04("code_parsing_04")]
#[case::cp05("code_parsing_05")]
fn ok_code(#[case] test_case: &str) {
    rst_vs_yaml!("directives/code", test_case);
}

#[rstest]
#[case::c03("code_03", PE::InvalidValue)]
#[case::cp03("code_parsing_03", PE::InvalidValue)]
fn err_code(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("directives/code", test_case, expected_error);
}

#[rstest]
#[case::i00("image_00")]
fn ok_image(#[case] test_case: &str) {
    rst_vs_yaml!("directives/image", test_case)
}

#[rstest]
#[case::i01("image_01", PE::InvalidValue)]
fn err_image(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("directives/image", test_case, expected_error);
}

#[test]
fn directive_fields_use_configured_modes_and_unknown_fields_are_raw() {
    let input = ".. image:: example.svg\n   :height: -1.5mm\n   :width: 10\n   :alt: *text*\n   :other: *raw*\n\n.. custom::\n   :unknown: *raw*\n";
    let output = parse(input, &ParserConfig::default());
    assert!(
        output.diagnostics.error.is_none(),
        "{:?}",
        output.diagnostics.error
    );
    let ast = AstNode::to_json(&output.ast.unwrap());
    let fields = &ast["children"][0]["children"][0]["children"];
    assert_eq!(fields[0]["children"][0]["class"], "Value");
    assert_eq!(fields[0]["children"][0]["attributes"]["value"], -1.5);
    assert_eq!(fields[0]["children"][0]["attributes"]["unit"], "mm");
    assert_eq!(fields[1]["children"][0]["attributes"]["value"], 10);
    assert!(fields[1]["children"][0]["attributes"].get("unit").is_none());
    assert_eq!(fields[2]["children"][0]["class"], "Block");
    assert_eq!(fields[3]["children"][0]["class"], "RawContent");
    assert_eq!(fields[3]["children"][0]["attributes"]["text"], "*raw*\n");
    assert_eq!(
        ast["children"][2]["children"][0]["children"][0]["children"][0]["class"],
        "RawContent"
    );
}

#[test]
fn free_fields_default_to_rst_and_accept_mode_overrides() {
    let mut config = ParserConfig::default();
    config.free_field_modes.insert("raw".into(), FieldMode::Raw);
    config
        .free_field_modes
        .insert("value".into(), FieldMode::Value);
    let output = parse(":normal: *rst*\n:raw: *raw*\n:value: 2 kg\n", &config);
    assert!(
        output.diagnostics.error.is_none(),
        "{:?}",
        output.diagnostics.error
    );
    let ast = AstNode::to_json(&output.ast.unwrap());
    let fields = &ast["children"][0]["children"];
    assert_eq!(fields[0]["children"][0]["class"], "Block");
    assert_eq!(fields[1]["children"][0]["class"], "RawContent");
    assert_eq!(fields[2]["children"][0]["class"], "Value");
    assert_eq!(fields[2]["children"][0]["attributes"]["unit"], "kg");
}

#[rstest]
#[case("")]
#[case("abc")]
#[case("1 2")]
#[case("1e")]
#[case("1e9999")]
#[case("10px\n      continuation")]
fn invalid_value_fields_are_errors(#[case] value: &str) {
    let input = format!(".. image:: example.svg\n   :height: {value}\n   :width: 12px\n");
    let output = parse(&input, &ParserConfig::default());
    let error = output.diagnostics.error.unwrap();
    assert_eq!(error.code, PE::InvalidValue);
    assert_eq!(error.pos_start.line, 2);
    assert_eq!(error.pos_end.line, 2);
    assert!(output.ast.is_none());
}
