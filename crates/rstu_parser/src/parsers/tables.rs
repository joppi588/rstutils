// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use crate::parser_errors::ParserError;
use crate::token::{TokenCategory as TC, TokenKind as TK};
use crate::token_stream::{Position, TokenStream};

pub(crate) fn parse_simple_table(stream: &mut TokenStream) -> Result<NodeRef, ParserError> {
    debug_assert_eq!(stream.kind_at_cursor(), TK::SimpleTableLine2);
    let mut has_title: bool = false;
    let simple_table = AstNode::new_ref(NodeClass::SimpleTable);
    let start_column = stream.position_at_cursor().column;
    let col_definition = stream.consume().lexeme;
    let grid = simple_table_column_boundaries(&col_definition, start_column);
    log::debug!("Simple table column boundaries: {grid:?}");
    stream.consume_newline();

    loop {
        let position = stream.position_at_cursor();
        let token = stream.consume();
        let kind_next_line = stream.kind_at_nextline();
        let mut row_text = String::new();
        match (token.kind, kind_next_line) {
            (TK::SimpleTableLine2, _) if !has_title => {
                has_title = true;
                let column_boundaries = simple_table_column_boundaries(&token.lexeme, start_column);
                let cells = parse_line(&row_text, &column_boundaries, &position)?;
                for cell in cells {
                    simple_table.push_child(cell.with_attr("title", true));
                }
            }
            (TK::SimpleTableLine2, kind) if matches!(kind, TK::BlankLine | TK::EoF) => {
                let column_boundaries = simple_table_column_boundaries(&token.lexeme, start_column);
                let cells = parse_line(&row_text, &column_boundaries, &position)?;
                for cell in cells {
                    simple_table.push_child(cell);
                }
                break;
            }
            (TK::SimpleTableLine1, _) => {
                let column_boundaries = simple_table_column_boundaries(&token.lexeme, start_column);
                let cells = parse_line(&row_text, &column_boundaries, &position)?;
                for cell in cells {
                    simple_table.push_child(cell);
                }
            }
            (TK::SimpleTableLine2, _) => {
                return Err(ParserError::SimpleTableTooManySeparators { position: position });
            }
            (TK::Indent | TK::BlankLine, _) => {
                row_text.push_str(&stream.consume_text_incl_newline())
            }
            _ => {
                let cells = parse_line(&row_text, &grid, &position)?;
                for cell in cells {
                    simple_table.push_child(cell);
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

fn parse_line(
    content: &str,
    column_boundaries: &Vec<(usize, usize)>,
    position: &Position,
) -> Result<Vec<NodeRef>, ParserError> {
    return Err(ParserError::SimpleTableColumnMismatch {
        position: *position, // TODO : Return a generic error/None and add the position upstream.
    });
}

pub(crate) fn parse_grid_table(stream: &mut TokenStream) -> Result<NodeRef, ParserError> {
    debug_assert_eq!(stream.token_at_cursor().kind, TK::GTHLine);
    let table = AstNode::new_ref(NodeClass::Table);
    let mut row = AstNode::new_ref(NodeClass::TableRow);
    let mut open_cells: Vec<NodeRef> = Vec::new();
    let mut grid_rows: Vec<usize> = vec![];
    let mut grid_cols: Vec<usize> = vec![];

    loop {
        let position = stream.position_at_cursor();

        match stream.kind_at_cursor() {
            TK::GTHLine | TK::GTH2Line => {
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
                let as_title = token.kind == TK::GTH2Line;
                close_cells(&mut open_cells, col_start, col_end, &position, as_title)?;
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
        return Err(ParserError::GridTableNotFinished {
            position: stream.position_at_cursor(),
        });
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
    is_title: bool,
) -> Result<(), ParserError> {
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
                    result = Err(ParserError::GridTableCellInconsistentLine {
                        position: *position,
                    });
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

fn cell_content_line(stream: &mut TokenStream, grid_cols: &[usize]) -> Result<String, ParserError> {
    let mut text = String::new();
    loop {
        text.push_str(&stream.consume_text_until(&[
            TK::GTV,
            TK::GTHLine,
            TK::GTH2Line,
            TK::GTRight,
            TK::NewLine,
        ]));
        if stream.kind_at_cursor() == TK::NewLine {
            return Err(ParserError::GridTableCellNotClosed {
                position: stream.position_at_cursor(),
            });
        }
        if grid_cols.contains(&stream.position_at_cursor().column) {
            break;
        }
        text.push_str(&stream.consume().lexeme);
    }
    Ok(text.strip_suffix(" ").unwrap().to_string())
}

#[cfg(test)]
mod tests {
    use super::simple_table_column_boundaries;

    #[test]
    fn simple_table_boundaries_follow_column_edges() {
        assert_eq!(
            simple_table_column_boundaries("=====  ==   =======", 1),
            vec![(1, 6), (8, 10), (13, 20)]
        );
    }

    #[test]
    fn simple_table_boundaries_include_indentation() {
        assert_eq!(
            simple_table_column_boundaries("= === ", 5),
            vec![(5, 6), (7, 10)]
        );
    }
}
