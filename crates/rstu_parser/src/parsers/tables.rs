// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use crate::token::{TokenCategory as TC, TokenKind as TK};
use crate::token_stream::{Position, TokenStream};
use rstu_diagnostics::{Code, Diagnostic};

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
    let mut row_position = stream.position_at_cursor();

    loop {
        let position = stream.position_at_cursor();
        let kind_next_line = stream.kind_at_nextline();
        match (stream.kind_at_cursor(), kind_next_line) {
            (TK::SimpleTableLine2 | TK::Separator, kind)
                if matches!(kind, TK::BlankLine | TK::EoF)
                    && stream.token_at_cursor().lexeme.starts_with('=') =>
            {
                let column_boundaries =
                    simple_table_column_boundaries(&stream.consume().lexeme, start_column);
                if let Some(row) = parse_row(&row_text, &column_boundaries, &row_position, false)? {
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
                if let Some(row) = parse_row(&row_text, &column_boundaries, &row_position, true)? {
                    simple_table.push_child(row);
                }
                row_text = String::new();
                stream.consume_newline();
                row_position = stream.position_at_cursor();
            }
            (TK::SimpleTableLine1 | TK::Separator, _)
                if stream.token_at_cursor().lexeme.starts_with('-') =>
            {
                let column_boundaries =
                    simple_table_column_boundaries(&stream.consume().lexeme, start_column);
                if let Some(row) = parse_row(&row_text, &column_boundaries, &row_position, false)? {
                    simple_table.push_child(row);
                }
                row_text = String::new();
                stream.consume_newline();
                row_position = stream.position_at_cursor();
            }
            (TK::SimpleTableLine2 | TK::Separator, _)
                if stream.token_at_cursor().lexeme.starts_with('=') =>
            {
                return Err(Diagnostic::new(
                    Code::SimpleTableTooManySeparators,
                    position,
                    stream.position_at_cursor_end(),
                    &[],
                ));
            }
            (TK::Indent | TK::BlankLine, _) => {
                if row_text.is_empty() {
                    row_position = position;
                }
                let indent = stream.consume().lexeme;
                for line in stream.consume_text_until(&[TK::Dedent]).lines() {
                    row_text.push_str(&indent);
                    row_text.push_str(line);
                }
                stream.consume(); // Dedent // TODO: Compare indent and dedent and error if mismatch.
            }
            _ => {
                if !row_text.is_empty() {
                    if let Some(row) = parse_row(&row_text, &grid, &row_position, false)? {
                        simple_table.push_child(row);
                    }
                }
                row_position = position;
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
    position: &Position,
    is_title: bool,
) -> Result<Option<NodeRef>, Diagnostic> {
    let Some(&(base, _)) = column_boundaries.first() else {
        return Ok(None);
    };
    let last = column_boundaries.len() - 1;
    let mut texts: Vec<Vec<String>> = vec![Vec::new(); column_boundaries.len()];

    let mut line_offset = 0;
    for line_with_ending in content.split_inclusive('\n') {
        let line = line_with_ending
            .strip_suffix('\n')
            .unwrap_or(line_with_ending);
        let line = line.strip_suffix('\r').unwrap_or(line);
        let line_position = position.advance(&content[..line_offset]);
        let mismatch = || {
            Diagnostic::new(
                Code::SimpleTableColumnMismatch,
                line_position,
                line_position + line.chars().count(),
                &[],
            )
        };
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
                return Err(mismatch());
            }
            let cell_end = if i == last { chars.len() } else { end };
            texts[i].push(slice(start, cell_end).trim().to_string());
            cursor = cell_end;
        }
        line_offset += line_with_ending.len();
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

pub(crate) fn parse_grid_table(stream: &mut TokenStream) -> Result<NodeRef, Diagnostic> {
    debug_assert_eq!(stream.token_at_cursor().kind, TK::GTHLineL);
    let table = AstNode::new_ref(NodeClass::Table);
    let mut row = AstNode::new_ref(NodeClass::TableRow);
    let mut open_cells: Vec<NodeRef> = Vec::new();
    let mut grid_rows: Vec<usize> = vec![];
    let mut grid_cols: Vec<usize> = vec![];

    loop {
        let position = stream.position_at_cursor();

        match stream.kind_at_cursor() {
            TK::GTHLineL | TK::GTH2LineL | TK::GTHLine | TK::GTH2Line => {
                let token = stream.consume();
                if !grid_rows.contains(&position.line)
                    && stream
                        .kind_at_nextline()
                        .is(TC::GRID_TABLE_CELL_BOUNDARY_LEFT)
                {
                    row = AstNode::new_ref(NodeClass::TableRow);
                    grid_rows.push(position.line);
                    table.push_child(row.clone());
                }
                let col_start = position.column;
                let col_end = col_start + token.len();
                grid_cols.push(col_start);
                grid_cols.push(col_end);
                let as_title = matches!(token.kind, TK::GTH2LineL | TK::GTH2Line);
                let position_end = position + token.lexeme.chars().count();
                close_cells(
                    &mut open_cells,
                    col_start,
                    col_end,
                    &position,
                    position_end,
                    as_title,
                )?;
            }

            TK::LineBlock | TK::GTV => {
                stream.consume();
                if stream.kind_at_cursor() == TK::NewLine {
                    continue;
                };
                let text = cell_content_line(stream, &grid_cols)?;
                let col_start = position.column;
                let col_end = col_start + text.len() + 3;
                if let Some(cell) = find_open_cell(&open_cells, col_start, col_end) {
                    let mut cell = cell.borrow_mut();
                    let raw = cell.attributes.get_str("raw").unwrap_or_default();
                    cell.attributes.insert("raw", format!("{raw}\n{text}"));
                    continue;
                }
                // TODO: Treat padding spaces.
                let cell: std::rc::Rc<std::cell::RefCell<AstNode>> =
                    AstNode::new_ref(NodeClass::TableCell)
                        .with_attr("col_start", col_start)
                        .with_attr("row_start", position.line - 1)
                        .with_attr("col_end", col_end)
                        .with_attr("raw", text);
                open_cells.push(cell.clone());
                row.push_child(cell);
            }
            TK::GTRight => {
                stream.consume();
            }
            TK::NewLine => {
                stream.consume();
                if !stream
                    .kind_at_cursor()
                    .is(TC::GRID_TABLE_CELL_BOUNDARY_LEFT)
                {
                    break;
                }
            }
            _ => {
                let text = cell_content_line(stream, &grid_cols)?;
                let col_start = position.column - 1;
                let col_end = col_start + text.len() + 2;
                if let Some(cell) = find_open_cell(&open_cells, col_start, col_end) {
                    let mut cell = cell.borrow_mut();
                    let raw = cell.attributes.get_str("raw").unwrap_or_default();
                    cell.attributes.insert("raw", format!("{raw}\n{text}"));
                }
            }
        }
    }
    if !open_cells.is_empty() {
        return Err(Diagnostic::new(
            Code::GridTableNotFinished,
            stream.position_at_cursor(),
            stream.position_at_eol(),
            &[],
        ));
    }
    Ok(table)
}

fn find_open_cell(open_cells: &[NodeRef], col_start: usize, col_end: usize) -> Option<&NodeRef> {
    open_cells.iter().find(|cell| {
        let cell = cell.borrow();
        cell.attributes.get_usize("col_start") == Some(col_start)
            && cell.attributes.get_usize("col_end") == Some(col_end)
    })
}

fn close_cells(
    open_cells: &mut Vec<NodeRef>,
    col_start: usize,
    col_end: usize,
    position: &Position,
    position_end: Position,
    is_title: bool,
) -> Result<(), Diagnostic> {
    let mut result = Ok(());
    open_cells.retain(|cell| {
        let mut cell = cell.borrow_mut();
        let cell_start = cell
            .attributes
            .get_usize("col_start")
            .expect("active table cell must have a col_start");
        let cell_end = cell
            .attributes
            .get_usize("col_end")
            .expect("active table cell must have a col_end");
        if col_start < cell_end && col_end > cell_start {
            cell.attributes.insert("row_end", position.line);
            match cell.attributes.get_str("is_title") {
                None => {
                    cell.attributes.insert("is_title", is_title);
                }
                Some(existing) if existing != is_title.to_string() => {
                    result = Err(Diagnostic::new(
                        Code::GridTableCellInconsistentLine,
                        *position,
                        position_end,
                        &[],
                    ));
                }
                Some(_) => {}
            }
            false
        } else {
            true
        }
    });
    result
}

fn cell_content_line(stream: &mut TokenStream, grid_cols: &[usize]) -> Result<String, Diagnostic> {
    let line_start = stream.position_at_cursor();
    let mut text = String::new();
    loop {
        text.push_str(&stream.consume_text_until(&[
            TK::GTV,
            TK::GTHLineL,
            TK::GTH2LineL,
            TK::GTHLine,
            TK::GTH2Line,
            TK::GTRight,
            TK::NewLine,
        ]));
        if stream.kind_at_cursor() == TK::NewLine {
            return Err(Diagnostic::new(
                Code::GridTableCellNotClosed,
                line_start,
                stream.position_at_eol(),
                &[],
            ));
        }
        if grid_cols.contains(&stream.position_at_cursor().column) {
            break;
        }
        text.push_str(&stream.consume().lexeme);
    }
    Ok(text.strip_suffix(" ").unwrap().to_string())
}
