// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use crate::parser_errors::ParserError;
use crate::token::{TokenCategory as TC, TokenKind as TK};
use crate::token_stream::TokenStream;

pub(crate) fn parse_grid_table(stream: &mut TokenStream) -> Result<NodeRef, ParserError> {
    debug_assert_eq!(stream.token_at_cursor().kind, TK::GTColOneHLine);
    let table = AstNode::new_ref(NodeClass::Table);
    let mut row = AstNode::new_ref(NodeClass::TableRow);
    let mut open_cells: Vec<NodeRef> = Vec::new();

    loop {
        let position = stream.position_at_cursor();

        match stream.token_at_cursor().kind {
            TK::GTColOneHLine | TK::GTColOneH2Line => {
                let token = stream.consume();
                if stream
                    .token_at_nextline()
                    .kind
                    .is(TC::GRID_TABLE_CELL_BOUNDARY_LEFT)
                {
                    row = AstNode::new_ref(NodeClass::TableRow);
                    table.push_child(row.clone());
                }
                let col_start = position.column;
                let col_end = col_start + token.len() - 1;
                let is_title = token.kind.is(&[TK::GTColOneH2Line, TK::GTCellH2Line]);
                close_cells(&mut open_cells, col_start, col_end, position.line, is_title);
            }

            TK::GTCellHLine | TK::GTCellH2Line => {
                let token = stream.consume();
                let col_start = position.column - 1;
                let col_end = col_start + token.len();
                let is_title = token.kind.is(&[TK::GTColOneH2Line, TK::GTCellH2Line]);
                close_cells(&mut open_cells, col_start, col_end, position.line, is_title);
            }
            TK::LineBlock | TK::GTVertMid => {
                stream.consume();
                if stream.token_at_cursor().kind == TK::NewLine {
                    continue;
                };
                let text = cell_content_line(stream)?;
                let col_start = position.column;
                let col_end = col_start + text.len() + 3;
                if let Some(cell) = find_open_cell(&open_cells, col_start, col_end) {
                    let mut cell = cell.borrow_mut();
                    let raw = cell.attributes.get_str("raw").unwrap_or_default();
                    cell.attributes.insert("raw", format!("{raw}\n{text}"));
                    continue;
                }
                // TODO: Treat boundary and padding spaces.
                let cell = AstNode::new_ref(NodeClass::TableCell)
                    .with_attr("col_start", col_start)
                    .with_attr("row_start", position.line - 1)
                    .with_attr("col_end", col_end)
                    .with_attr("raw", text);
                open_cells.push(cell.clone());
                row.push_child(cell);
            }
            TK::GTVertRight => {
                stream.consume();
            }
            TK::NewLine => {
                stream.consume();
                if !stream
                    .token_at_cursor()
                    .kind
                    .is(TC::GRID_TABLE_CELL_BOUNDARY_LEFT)
                {
                    break;
                }
            }
            TK::Spaces => {
                let text = cell_content_line(stream)?;
                let col_start = position.column - 1;
                let col_end = col_start + text.len() + 3;
                if let Some(cell) = find_open_cell(&open_cells, col_start, col_end) {
                    let mut cell = cell.borrow_mut();
                    let raw = cell.attributes.get_str("raw").unwrap_or_default();
                    cell.attributes.insert("raw", format!("{raw}\n{text}"));
                }
            }
            _ => return Err(ParserError::GridTableNotFinished { position }), //TODO: rather an Error
        }
    }

    // finalize table: Ensure all cells are closed
    // (TK::GtVerticalSeparator | TK::LineBlock, _) => {
    //             // TODO: Move this out of the loop and check that all cells are closed properly.
    //             return Err(ParserError::GridTableNotFinished { position });
    //         }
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
    active_row: &mut Vec<NodeRef>,
    col_start: usize,
    col_end: usize,
    line_current: usize,
    is_title: bool,
) {
    active_row.retain(|cell| {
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
            cell.attributes.insert("row_end", line_current);
            cell.attributes.insert("is_title", is_title);
            false
        } else {
            true
        }
    });
}

fn cell_content_line(stream: &mut TokenStream) -> Result<String, ParserError> {
    // TODO: Loop until a known column border or newline is reached. Error in the latter case.
    let text = stream.consume_text_until(&[
        TK::GTVertMid,
        TK::GTColOneHLine,
        TK::GTColOneH2Line,
        TK::GTVertRight,
        TK::NewLine,
    ]);
    let text = text
        .strip_prefix(" ")
        .unwrap()
        .strip_suffix(" ")
        .unwrap()
        .to_string();
    if stream.token_at_cursor().kind == TK::NewLine {
        return Err(ParserError::GridTableCellNotClosed {
            position: stream.position_at_cursor(),
        });
    }
    Ok(text)
}
