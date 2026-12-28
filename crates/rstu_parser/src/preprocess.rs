// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

const TAB_WIDTH: usize = 8;

pub(super) fn normalize_source(input: &str) -> String {
    let mut output = String::with_capacity(input.len() + 4);
    output.push_str("\n\n");

    for line in input.split_inclusive('\n') {
        let (content, ending) = match line.strip_suffix('\n') {
            Some(content) => match content.strip_suffix('\r') {
                Some(content) => (content, "\r\n"),
                None => (content, "\n"),
            },
            None => (line, ""),
        };
        let mut expanded = String::with_capacity(content.len());
        let mut column: usize = 0;
        for character in content.chars() {
            if character == '\t' {
                let width = TAB_WIDTH - column % TAB_WIDTH;
                expanded.push_str(&rstu_lexer::spaces(width));
                column += width;
            } else {
                expanded.push(character);
                column += 1;
            }
        }
        output.push_str(expanded.trim_end_matches(' '));
        if output.ends_with("\\") {
            output.push_str(" ");
        }
        output.push_str(ending);
    }

    if !input.ends_with('\n') {
        output.push('\n');
    }
    output.push('\n');
    output
}

#[cfg(test)]
mod tests {
    use super::normalize_source;

    /// GIVEN tabs at different columns, including after a Unicode character
    /// WHEN the input is preprocessed
    /// THEN tabs expand to the next eight-column stop
    #[test]
    fn preprocess_input_expands_tabs_at_column_stops() {
        assert_eq!(
            normalize_source("\tindent\na\tb\t\u{e9}\tx"),
            "\n\n        indent\na       b       \u{e9}       x\n\n"
        );
    }

    /// GIVEN trailing spaces, tabs, and blank lines with mixed line endings
    /// WHEN the input is preprocessed
    /// THEN trailing spaces are removed and line endings are preserved
    #[test]
    fn preprocess_input_trims_line_ends() {
        assert_eq!(
            normalize_source("  text  \t\r\n \t\n\nlast  "),
            "\n\n  text\r\n\n\nlast\n\n"
        );
    }

    /// GIVEN empty input and input with existing final newlines
    /// WHEN the input is preprocessed
    /// THEN it ends in a newline without adding extra blank lines
    #[test]
    fn preprocess_input_ensures_final_newline() {
        assert_eq!(normalize_source(""), "\n\n\n\n");
        assert_eq!(normalize_source("text\n\n"), "\n\ntext\n\n\n");
        assert_eq!(normalize_source("text"), "\n\ntext\n\n");
        assert_eq!(
            normalize_source("escaped\\ (blank)\\\n"),
            "\n\nescaped\\ (blank)\\ \n\n"
        );
    }
}
