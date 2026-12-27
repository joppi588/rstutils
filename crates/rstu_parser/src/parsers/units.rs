// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT
use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};
use rstu_diagnostics::{Code, Diagnostic};
use rstu_lexer::token::TokenKind as TK;
use rstu_lexer::token_stream::TokenStream;

enum ParsedNumber {
    Integer(i64),
    Unsigned(u64),
    Float(f64),
}

fn number_from_text(text: &str) -> Option<ParsedNumber> {
    let result = text
        .parse::<i64>()
        .ok()
        .map(ParsedNumber::Integer)
        .or_else(|| text.parse::<u64>().ok().map(ParsedNumber::Unsigned))
        .or_else(|| {
            text.parse::<f64>()
                .ok()
                .filter(|value| value.is_finite())
                .map(ParsedNumber::Float)
        });
    result
}

// TODO: #583: Unify (parse_value takes an optional unit, None is treated as "unit-less")

pub(crate) fn parse_number(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    let start = stream.position_at_cursor();
    let end = stream.position_at_eol();
    let text = stream.consume_text_incl_newline();
    let trimmed_text = text.trim();

    match number_from_text(trimmed_text) {
        Some(number) => {
            let node = AstNode::new_ref(NodeClass::Value);
            match number {
                ParsedNumber::Integer(value) => node.with_attr("value", value),
                ParsedNumber::Unsigned(value) => node.with_attr("value", value),
                ParsedNumber::Float(value) => node.with_attr("value", value),
            };
            Ok(node)
        }
        None => Err(Diagnostic::new(
            Code::InvalidNumber,
            start,
            end,
            &[&trimmed_text],
        )),
    }
}

pub(crate) fn parse_number_pixel(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    let start = stream.position_at_cursor();
    let end = stream.position_at_eol();
    let text = stream.consume_text_until(&[TK::NewLine]);
    if stream.kind_at_cursor() == TK::NewLine {
        stream.consume_newline();
    }

    let trimmed_text = text.trim();
    let Some(raw_number_text) = trimmed_text.strip_suffix("px") else {
        return Err(Diagnostic::new(
            Code::InvalidPixel,
            start,
            end,
            &[&trimmed_text],
        ));
    };

    let number_text = raw_number_text.trim_end();
    let separator_len = raw_number_text.len() - number_text.len();
    let valid_number = separator_len <= 1
        && !number_text.is_empty()
        && number_text.bytes().all(|byte| byte.is_ascii_digit());
    let value = number_text.parse::<u64>().ok().filter(|value| *value > 0);

    match (valid_number, value) {
        (true, Some(value)) => {
            let node = AstNode::new_ref(NodeClass::Value);
            node.with_attr("value", value).with_attr("unit", "px");
            Ok(node)
        }
        _ => Err(Diagnostic::new(
            Code::InvalidPixel,
            start,
            end,
            &[&trimmed_text],
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_number, parse_number_pixel};
    use rstu_ast::NodeClass;
    use rstu_diagnostics::Code;
    use rstu_lexer::{token::TokenKind as TK, tokenize};

    #[test]
    fn parses_numbers_and_preserves_integer_boundaries() {
        for (input, expected) in [
            ("-9223372036854775808", "-9223372036854775808"),
            ("18446744073709551615", "18446744073709551615"),
            ("-1.25", "-1.25"),
            ("1e2", "100"),
        ] {
            let mut stream = tokenize(input);
            stream.consume();
            let node = parse_number(&mut stream).unwrap();
            assert_eq!(node.borrow().class, NodeClass::Value);
            assert_eq!(
                node.borrow().attributes.get_str("value").as_deref(),
                Some(expected)
            );
            assert_eq!(stream.kind_at_cursor(), TK::EoF);
        }
    }

    #[test]
    fn rejects_invalid_numbers() {
        for input in ["", "abc", "12px", "1 2", "NaN", "inf", "1e9999"] {
            let mut stream = tokenize(input);
            stream.consume();
            assert_eq!(
                parse_number(&mut stream).unwrap_err().code,
                Code::InvalidNumber,
                "{input:?}"
            );
        }
    }

    #[test]
    fn parses_only_positive_integer_pixels() {
        for (input, expected) in [
            ("1px", "1"),
            (" 20 px ", "20"),
            ("18446744073709551615px", "18446744073709551615"),
        ] {
            let mut stream = tokenize(input);
            stream.consume();
            let node = parse_number_pixel(&mut stream).unwrap();
            assert_eq!(node.borrow().class, NodeClass::Value);
            assert_eq!(
                node.borrow().attributes.get_str("value").as_deref(),
                Some(expected)
            );
            assert_eq!(
                node.borrow().attributes.get_str("unit").as_deref(),
                Some("px")
            );
        }
        for input in [
            "0px",
            "-1px",
            "+1px",
            "1.5px",
            "1mm",
            "1",
            "1  px",
            "18446744073709551616px",
        ] {
            let mut stream = tokenize(input);
            stream.consume();
            assert_eq!(
                parse_number_pixel(&mut stream).unwrap_err().code,
                Code::InvalidPixel,
                "{input:?}"
            );
        }
    }
}
