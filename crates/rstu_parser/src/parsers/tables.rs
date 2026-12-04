// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use crate::parser_errors::ParserError;
use crate::token::{TokenCategory as TC, TokenKind as TK};
use crate::token_stream::TokenStream;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Grid {
    rows: Vec<usize>,
    columns: Vec<usize>,
}

impl Grid {
    pub(crate) fn insert_row(&mut self, row: usize) {
        if !self.contains_row(row) {
            let index = self.rows.partition_point(|&position| position <= row);
            self.rows.insert(index, row);
        }
    }

    pub(crate) fn insert_column(&mut self, column: usize) {
        if !self.contains_column(column) {
            let index = self.columns.partition_point(|&position| position <= column);
            self.columns.insert(index, column);
        }
    }

    pub(crate) fn contains_row(&self, row: usize) -> bool {
        self.rows.binary_search(&row).is_ok()
    }

    pub(crate) fn contains_column(&self, column: usize) -> bool {
        self.columns.binary_search(&column).is_ok()
    }
}

pub(crate) fn parse_grid_table(stream: &mut TokenStream) -> Result<NodeRef, ParserError> {
    debug_assert_eq!(
        stream.token_at_cursor().kind,
        TK::GridTableHorizontalCellBoundaryLeft
    );
    let table = AstNode::new_ref(NodeClass::Table);
    let mut row = AstNode::new_ref(NodeClass::TableRow);
    let mut active_row: Vec<NodeRef> = Vec::new();

    let position = stream.position_at_cursor();
    loop {
        match stream.token_at_cursor().kind {
            kind if kind.is(TC::GRID_TABLE_BOUNDARY_LEFT) => {
                parse_table_row(stream, &table, &mut row, &mut active_row)?;
            }
            _ => {
                break;
            }
        }
    }
    // finalize table: Ensure all cells are closed
    // (TK::GridTableVerticalSeparator | TK::LineBlock, _) => {
    //             // TODO: Move this out of the loop and check that all cells are closed properly.
    //             return Err(ParserError::GridTableNotFinished { position });
    //         }
    Ok(table)
}

fn parse_table_row(
    stream: &mut TokenStream,
    table: &NodeRef,
    row: &mut NodeRef,
    active_row: &mut Vec<NodeRef>,
) -> Result<(), ParserError> {
    let row_current = stream.position_at_cursor().line;

    loop {
        let token = stream.token_at_cursor();
        let position = stream.position_at_cursor();

        match token.kind {
            TK::GridTableHorizontalCellBoundaryLeft
            | TK::GridTableHorizontalTitleBoundaryLeft
            | TK::GridTableHorizontalCellBoundaryRight
            | TK::GridTableHorizontalTitleBoundaryRight => {
                if matches!(
                    token.kind,
                    TK::GridTableHorizontalCellBoundaryLeft
                        | TK::GridTableHorizontalTitleBoundaryLeft
                ) {
                    *row = AstNode::new_ref(NodeClass::TableRow);
                }
                if stream
                    .token_at_nextline()
                    .kind
                    .is(TC::GRID_TABLE_BOUNDARY_LEFT)
                {
                    table.push_child((*row).clone());
                };
                let col_start = position.column;
                let col_end = col_start + token.len() - 1;
                close_cells(
                    active_row,
                    col_start,
                    col_end,
                    row_current,
                    token.kind.is(&[
                        TK::GridTableHorizontalTitleBoundaryLeft,
                        TK::GridTableHorizontalTitleBoundaryRight,
                    ]),
                );
            }
            TK::GridTableVerticalSeparator | TK::LineBlock => {
                // TODO: distinguish existing vs new cell
                stream.consume(); // boundary
                let col_start = position.column;
                let cell = AstNode::new_ref(NodeClass::TableCell)
                    .with_attr("col_start", col_start)
                    .with_attr("row_start", position.line - 1);
                let text = cell_content_line(stream)?;
                // TODO: Treat boundary and padding spaces.
                cell.with_attr("col_end", col_start + text.len() + 2)
                    .with_attr("raw", text); // TODO: Add, not replace the text.

                active_row.push(cell.clone());
                row.push_child(cell);
            }
            TK::NewLine => {
                stream.consume_newline();
                // TODO: Replace active grid_cols by collected.
                break;
            }
            _ => {
                return Err(ParserError::GridTableInvalidLine {
                    position: position,
                    lexeme: token.lexeme,
                });
            }
        }
        stream.consume();
    }
    return Ok(());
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
    let text =
        stream.consume_text_until(&[TK::GridTableVerticalSeparator, TK::LineBlock, TK::NewLine]);
    Ok(text)
}
