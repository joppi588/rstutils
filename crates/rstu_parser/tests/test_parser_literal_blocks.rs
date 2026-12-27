// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstest::rstest;
use rstu_parser::parse_with_defaults;
use rstu_parser::Code as PE;

#[path = "common/mod.rs"]
mod test_parser;
use test_parser::rst_err;
use test_parser::rst_vs_yaml;

#[rstest]
#[case("module_function")]
#[case::i00("indented_literal_blocks_00")]
#[case::i01("indented_literal_blocks_01")]
#[case::i02("indented_literal_blocks_02")]
#[case::i03("indented_literal_blocks_03")]
#[case::i04("indented_literal_blocks_04")]
#[case::i05("indented_literal_blocks_05b")]
#[case::i06("indented_literal_blocks_06")]
#[case::i07("indented_literal_blocks_07")]
#[case::i08("indented_literal_blocks_08")]
#[case::i09("indented_literal_blocks_09")]
#[case::i10("indented_literal_blocks_10")]
#[case::i11("indented_literal_blocks_11")]
#[case::i13a("indented_literal_blocks_13a")]
#[case::i13b("indented_literal_blocks_13b")]
#[case::q00("quoted_literal_blocks_00")]
#[case::q01("quoted_literal_blocks_01")]
#[case::q02("quoted_literal_blocks_02")]
fn ok_literal_blocks(#[case] test_case: &str) {
    rst_vs_yaml!("literal_blocks", test_case);
}

#[rstest]
#[case::i05a("indented_literal_blocks_05a", PE::MissingFinalBlankLine)]
#[case::i12("indented_literal_blocks_12", PE::LiteralBlockInvalidQuoteMarker)]
#[case::i14("indented_literal_blocks_14", PE::LiteralBlockMissingContent)]
#[case::q03("quoted_literal_blocks_03", PE::LiteralBlockInvalidQuoteMarker)]
#[case::q04("quoted_literal_blocks_04", PE::LiteralBlockInvalidQuoteMarker)]
#[case::q05("quoted_literal_blocks_05", PE::LiteralBlockInconsistentQuoteMarker)]
#[case::q06("quoted_literal_block_06", PE::LiteralBlockInvalidQuoteMarker)]
#[case::q07("quoted_literal_block_07", PE::LiteralBlockInconsistentQuoteMarker)]
fn err_literal_blocks(#[case] test_case: &str, #[case] expected_error: PE) {
    rst_err!("literal_blocks", test_case, expected_error);
}

#[rstest]
#[case('!')]
#[case('#')]
#[case('$')]
#[case('%')]
#[case('&')]
#[case('(')]
#[case(')')]
#[case('*')]
#[case('+')]
#[case(',')]
#[case('-')]
#[case('.')]
#[case('/')]
#[case(':')]
#[case(';')]
#[case('<')]
#[case('=')]
#[case('>')]
#[case('?')]
#[case('@')]
#[case('[')]
#[case('\\')]
#[case(']')]
#[case('^')]
#[case('_')]
#[case('`')]
#[case('{')]
#[case('|')]
#[case('}')]
#[case('~')]
fn ok_consistent_quoted_literal_markers(#[case] marker: char) {
    let source = format!("A paragraph::\n\n{marker}first\n{marker}second\n\n");
    assert!(
        parse_with_defaults(&source).diagnostics.error.is_none(),
        "marker {marker:?} should be accepted"
    );
}
