// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use rstu_ast::{AstNode, NodeClass, NodeRef, NodeRefExt};

use crate::parser_errors::ParserError;
use crate::token::{TokenCategory as TC, TokenKind as TK};
use crate::token_stream::TokenStream;

pub(crate) fn parse_grid_table(stream: &mut TokenStream) -> Result<NodeRef, ParserError> {
    debug_assert_eq!(
        stream.token_at_cursor().kind,
        TK::GridTableHorizontalCellBoundaryLeft
    );
    let table = AstNode::new_ref(NodeClass::Table);
    let mut row = AstNode::new_ref(NodeClass::TableRow);
    let mut active_row: Vec<NodeRef> = Vec::new();

    loop {
        let token = stream.token_at_cursor();
        let position = stream.position_at_cursor();

        match token.kind {
            TK::GridTableHorizontalCellBoundaryLeft
            | TK::GridTableHorizontalTitleBoundaryLeft
            | TK::GridTableHorizontalCellBoundaryRight
            | TK::GridTableHorizontalTitleBoundaryRight => {
                stream.consume(); // boundary
                if matches!(
                    token.kind,
                    TK::GridTableHorizontalCellBoundaryLeft
                        | TK::GridTableHorizontalTitleBoundaryLeft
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
                    &mut active_row,
                    col_start,
                    col_end,
                    position.line,
                    token.kind.is(&[
                        TK::GridTableHorizontalTitleBoundaryLeft,
                        TK::GridTableHorizontalTitleBoundaryRight,
                    ]),
                );
            }
            TK::GridTableVerticalSeparator | TK::LineBlock => {
                // TODO: distinguish existing vs new cell
                stream.consume(); // boundary
                if stream.token_at_cursor().kind == TK::NewLine {
                    continue;
                };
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
    // (TK::GridTableVerticalSeparator | TK::LineBlock, _) => {
    //             // TODO: Move this out of the loop and check that all cells are closed properly.
    //             return Err(ParserError::GridTableNotFinished { position });
    //         }
    Ok(table)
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
