// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use rstu_diagnostics::{Code, Diagnostic};
use rstu_lexer::token::TokenKind as TK;
use rstu_lexer::token_stream::TokenStream;

pub(crate) fn parse_simple_table(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert_eq!(stream.kind_at_cursor(), TK::SimpleTableLine2);
    let mut has_title: bool = false;
    let simple_table = AstNode::new_ref(NodeClass::SimpleTable);
    let start_column = stream.position_at_cursor().column;
    let col_definition = stream.consume().lexeme;
    let grid = simple_table_column_boundaries(&col_definition, start_column);
    log::debug!("Simple table column boundaries: {grid:?}");
    stream.consume_newline();
    let mut row_text = String::new();

    loop {
        let position = stream.position_at_cursor();
        match (stream.kind_at_cursor(), stream.kind_at_nextline()) {
            (TK::SimpleTableLine2 | TK::Separator, kind_next_line)
                if matches!(kind_next_line, TK::BlankLine | TK::EoF)
                    && stream.token_at_cursor().lexeme.starts_with('=') =>
            {
                let column_boundaries =
                    simple_table_column_boundaries(&stream.consume().lexeme, start_column);
                if let Some(row) = parse_row(&row_text, &column_boundaries, false)
                    .map_err(|code| Diagnostic::new(code, position, position, &[]))?
                {
                    simple_table.push_child(row);
                }
                stream.consume_newline();
                break;
            }
            (TK::SimpleTableLine2 | TK::Separator, _)
                if !has_title && stream.token_at_cursor().lexeme.starts_with('=') =>
            {
                has_title = true;
                let column_boundaries =
                    simple_table_column_boundaries(&stream.consume().lexeme, start_column);
                if let Some(row) = parse_row(&row_text, &column_boundaries, true)
                    .map_err(|code| Diagnostic::new(code, position, position, &[]))?
                {
                    simple_table.push_child(row);
                }
                row_text = String::new();
                stream.consume_newline();
            }
            (TK::SimpleTableLine1 | TK::Separator, _)
                if stream.token_at_cursor().lexeme.starts_with('-') =>
            {
                let column_boundaries =
                    simple_table_column_boundaries(&stream.consume().lexeme, start_column);
                if let Some(row) = parse_row(&row_text, &column_boundaries, false)
                    .map_err(|code| Diagnostic::new(code, position, position, &[]))?
                {
                    simple_table.push_child(row);
                }
                row_text = String::new();
                stream.consume_newline();
            }
            (TK::SimpleTableLine2 | TK::Separator, _)
                if stream.token_at_cursor().lexeme.starts_with('=') =>
            {
                return Err(Diagnostic::new(
                    Code::SimpleTableTooManySeparators,
                    position,
                    position,
                    &[],
                ));
            }
            (TK::Indent | TK::BlankLine, _) => {
                let indent = stream.consume().lexeme;
                for line in stream.consume_text_until(&[TK::Dedent]).lines() {
                    row_text.push_str(&indent);
                    row_text.push_str(line);
                }
                stream.consume(); // Dedent // TODO: Compare indent and dedent and error if mismatch.
            }
            _ => {
                if !row_text.is_empty() {
                    if let Some(row) = parse_row(&row_text, &grid, false)
                        .map_err(|code| Diagnostic::new(code, position, position, &[]))?
                    {
                        simple_table.push_child(row);
                    }
                }
                row_text = stream.consume_text_incl_newline();
            }
        }
    }

    Ok(simple_table)
}

fn simple_table_column_boundaries(definition: &str, start_column: usize) -> Vec<(usize, usize)> {
    let mut boundaries = Vec::new();
    let mut column = start_column;

    for part in definition.split_inclusive(char::is_whitespace) {
        let width = part.trim_end_matches(char::is_whitespace).chars().count();
        if width > 0 {
            boundaries.push((column, column + width));
        }
        column += part.chars().count();
    }
    boundaries
}

fn parse_row(
    content: &str,
    column_boundaries: &[(usize, usize)],
    is_title: bool,
) -> Result<Option<NodeRef>, Code> {
    let Some(&(base, _)) = column_boundaries.first() else {
        return Ok(None);
    };
    let last = column_boundaries.len() - 1;
    let mut texts: Vec<Vec<String>> = vec![Vec::new(); column_boundaries.len()];

    for line in content.lines() {
        let chars: Vec<char> = line.chars().collect();
        let slice = |from: usize, to: usize| -> String {
            let from = from.min(chars.len());
            let to = to.min(chars.len());
            chars[from..to].iter().collect()
        };
        let mut cursor = 0;
        for (i, &(start, end)) in column_boundaries.iter().enumerate() {
            let (start, end) = (start - base, end - base);
            // Text between the previous column and this one belongs to no cell.
            if !slice(cursor, start).trim().is_empty() {
                return Err(Code::SimpleTableColumnMismatch);
            }
            let cell_end = if i == last { chars.len() } else { end };
            texts[i].push(slice(start, cell_end).trim().to_string());
            cursor = cell_end;
        }
    }

    if texts.iter().all(|lines| lines.iter().all(String::is_empty)) {
        return Ok(None);
    }
    let row = AstNode::new_ref(NodeClass::TableRow);
    for lines in texts {
        let cell = AstNode::new_ref(NodeClass::TableCell)
            .with_attr("raw", lines.join("\n").trim_matches('\n').to_string());
        if is_title {
            cell.with_attr("title", true);
        }
        row.push_child(cell);
    }
    Ok(Some(row))
}
