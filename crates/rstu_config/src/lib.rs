// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

pub mod parser;

pub use parser::{FieldUnit, ParserConfig};

/// Configuration shared by rstu components.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    pub parser: ParserConfig,
}
