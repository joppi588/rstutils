// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use crate::parser_errors::ParserError;
use crate::token::{TokenCategory as TC, TokenKind as TK};
use crate::token_stream::TokenStream;

pub(crate) fn parse_grid_table(stream: &mut TokenStream) -> Result<NodeRef, ParserError> {
    debug_assert_eq!(stream.token_at_cursor().kind, TK::GTColOneHBoundary);
    let table = AstNode::new_ref(NodeClass::Table);
    let mut row = AstNode::new_ref(NodeClass::TableRow);
    let mut open_cells: Vec<NodeRef> = Vec::new();

    loop {
        let token = stream.token_at_cursor();
        let position = stream.position_at_cursor();

        match token.kind {
            TK::GTColOneHBoundary
            | TK::GTColOneHBoundaryTitle
            | TK::GTCellHBoundary
            | TK::GTCellHBoundaryTitle => {
                stream.consume(); // boundary
                if matches!(
                    token.kind,
                    TK::GTColOneHBoundary | TK::GTColOneHBoundaryTitle
                ) {
                    row = AstNode::new_ref(NodeClass::TableRow);
                }
                if stream
                    .token_at_nextline()
                    .kind
                    .is(TC::GRID_TABLE_BOUNDARY_LEFT)
                {
                    table.push_child(row.clone());
                };
                let col_start = position.column;
                let col_end = col_start + token.len() - 1;
                close_cells(
                    &mut open_cells,
                    col_start,
                    col_end,
                    position.line,
                    token
                        .kind
                        .is(&[TK::GTColOneHBoundaryTitle, TK::GTCellHBoundaryTitle]),
                );
            }
            TK::GTVSep | TK::LineBlock => {
                stream.consume(); // boundary
                if stream.token_at_cursor().kind == TK::NewLine {
                    continue;
                };
                let col_start = position.column;
                let text = cell_content_line(stream)?;
                let col_end = col_start + text.len() + 2;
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
            TK::NewLine => {
                stream.consume_newline();
                if !stream
                    .token_at_cursor()
                    .kind
                    .is(TC::GRID_TABLE_BOUNDARY_LEFT)
                {
                    break;
                }
                // TODO: Replace active grid_cols by collected.
            }
            _ => {
                return Err(ParserError::GridTableInvalidLine {
                    position: position,
                    lexeme: token.lexeme,
                });
            }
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
    row_current: usize,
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
        if col_start <= cell_end && cell_start <= col_end {
            cell.attributes.insert("row_end", row_current);
            cell.attributes.insert("is_title", is_title);
            false
        } else {
            true
        }
    });
}

fn cell_content_line(stream: &mut TokenStream) -> Result<String, ParserError> {
    // TODO: Loop until a known column border or newline is reached. Error in the latter case.
    let text = stream.consume_text_until(&[TK::GTVSep, TK::LineBlock, TK::NewLine]);
    Ok(text)
}
