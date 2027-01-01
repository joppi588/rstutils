// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use regex::Regex;
use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_diagnostics::{Code, Diagnostic, Position};
use std::sync::LazyLock;

static NUMBER_PREFIX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?").unwrap()
});

enum ParsedNumber {
    Integer(i64),
    Unsigned(u64),
    Float(f64),
}

fn number_from_text(text: &str) -> Option<ParsedNumber> {
    text.parse::<i64>()
        .ok()
        .map(ParsedNumber::Integer)
        .or_else(|| text.parse::<u64>().ok().map(ParsedNumber::Unsigned))
        .or_else(|| {
            text.parse::<f64>()
                .ok()
                .filter(|value| value.is_finite())
                .map(ParsedNumber::Float)
        })
}

fn value_from_text(text: &str) -> Option<NodeRef> {
    let text = text.strip_suffix('\n').unwrap_or(text);
    if text.contains('\n') {
        return None;
    }
    let text = text.trim();
    let number_end = NUMBER_PREFIX.find(text)?.end();
    let number = number_from_text(&text[..number_end])?;
    let suffix = &text[number_end..];
    let unit = suffix.trim();
    if unit.chars().any(char::is_whitespace)
        || NUMBER_PREFIX
            .find(unit)
            .is_some_and(|number| number.end() == unit.len())
        || (suffix == unit && matches!(unit, "e" | "E" | "e+" | "E+" | "e-" | "E-"))
    {
        return None;
    }

    let node = AstNode::new_ref(NodeClass::Value);
    match number {
        ParsedNumber::Integer(value) => node.with_attr("value", value),
        ParsedNumber::Unsigned(value) => node.with_attr("value", value),
        ParsedNumber::Float(value) => node.with_attr("value", value),
    };
    if !unit.is_empty() {
        node.with_attr("unit", unit);
    }
    Some(node)
}

pub(crate) fn parse_value(
    text: &str,
    start: Position,
    end: Position,
) -> Result<NodeRef, Diagnostic> {
    value_from_text(text)
        .ok_or_else(|| Diagnostic::new(Code::InvalidValue, start, end, &[&text.trim()]))
}

#[cfg(test)]
mod tests {
    use super::value_from_text;
    use rstest::rstest;
    use rstu_ast::NodeClass;

    #[rstest]
    #[case("-9223372036854775808", "-9223372036854775808", None)]
    #[case("18446744073709551615", "18446744073709551615", None)]
    #[case("-1.25", "-1.25", None)]
    #[case("+1e2", "100", None)]
    #[case("10px\n", "10", Some("px"))]
    #[case(" 12 kg \n", "12", Some("kg"))]
    #[case("50%", "50", Some("%"))]
    #[case("1e2em", "100", Some("em"))]
    #[case("1 e", "1", Some("e"))]
    #[case("-.5 °C", "-0.5", Some("°C"))]
    fn parses_values(#[case] input: &str, #[case] expected: &str, #[case] unit: Option<&str>) {
        let node = value_from_text(input).unwrap();
        let node = node.borrow();
        assert_eq!(node.class, NodeClass::Value);
        assert_eq!(node.attributes.get_str("value").as_deref(), Some(expected));
        assert_eq!(node.attributes.get_str("unit").as_deref(), unit);
    }

    #[rstest]
    #[case("")]
    #[case("abc")]
    #[case("1 2")]
    #[case("1 kg extra")]
    #[case("1e")]
    #[case("1e+")]
    #[case("NaN")]
    #[case("inf")]
    #[case("1e9999")]
    #[case("1.2.3")]
    #[case("1\n  more\n")]
    fn rejects_invalid_values(#[case] input: &str) {
        assert!(value_from_text(input).is_none(), "{input:?}");
    }
}
