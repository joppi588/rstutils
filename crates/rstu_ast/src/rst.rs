// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use crate::{AstNode, NodeClass as C, NodeRef};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RstSerializeError {
    class: C,
    message: String,
}

impl fmt::Display for RstSerializeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.class, self.message)
    }
}

impl std::error::Error for RstSerializeError {}

type Result<T> = std::result::Result<T, RstSerializeError>;

fn error(node: &AstNode, message: impl Into<String>) -> RstSerializeError {
    RstSerializeError {
        class: node.class,
        message: message.into(),
    }
}

fn required(node: &AstNode, key: &str) -> Result<String> {
    node.attributes
        .get_str(key)
        .ok_or_else(|| error(node, format!("missing attribute {key:?}")))
}

fn width(node: &AstNode, key: &str, default: usize) -> Result<usize> {
    match node.attributes.get(key) {
        None => Ok(default),
        Some(_) => node
            .attributes
            .get_str(key)
            .and_then(|value| value.parse().ok())
            .ok_or_else(|| error(node, format!("invalid {key:?}"))),
    }
}

struct Writer {
    output: String,
    indent: usize,
    line_start: bool,
}

impl Writer {
    fn new() -> Self {
        Self {
            output: String::new(),
            indent: 0,
            line_start: true,
        }
    }

    fn write(&mut self, text: &str) {
        for part in text.split_inclusive('\n') {
            if self.line_start && part != "\n" && !part.is_empty() {
                self.output.push_str(&" ".repeat(self.indent));
                self.line_start = false;
            }
            self.output.push_str(part);
            if part.ends_with('\n') {
                self.line_start = true;
            }
        }
    }

    fn children(&mut self, node: &AstNode) -> Result<()> {
        for child in &node.children {
            self.node(child)?;
        }
        Ok(())
    }

    fn hanging(&mut self, node: &AstNode, text: &str) -> Result<()> {
        let indent = width(node, "hanging_indent", 0)?;
        for (index, line) in text.split_inclusive('\n').enumerate() {
            if index > 0 {
                self.indent += indent;
            }
            self.write(line);
            if index > 0 {
                self.indent -= indent;
            }
        }
        Ok(())
    }

    fn child_text(&mut self, node: &AstNode) -> Result<()> {
        if node.attributes.get("hanging_indent").is_none() {
            return self.children(node);
        }
        let mut nested = Writer::new();
        nested.children(node)?;
        self.hanging(node, &nested.output)
    }

    fn item_body(
        &mut self,
        node: &AstNode,
        marker: &str,
        block: &NodeRef,
        minimum_space: usize,
    ) -> Result<()> {
        let block_ref = block.borrow();
        if block_ref.class != C::Block {
            return Err(error(node, "expected a Block child"));
        }
        // The parser records marker widths in UTF-8 bytes.
        let indent = width(&block_ref, "indent", marker.len() + 1)?;
        self.write(marker);
        let mut body = Writer::new();
        body.children(&block_ref)?;
        if !body.output.starts_with('\n') && !body.output.is_empty() {
            self.write(&" ".repeat(indent.saturating_sub(marker.len()).max(minimum_space)));
        }
        self.indent += indent;
        self.write(&body.output);
        self.indent -= indent;
        Ok(())
    }

    fn only_child<'a>(&self, node: &'a AstNode) -> Result<&'a NodeRef> {
        if node.children.len() != 1 {
            return Err(error(node, "expected exactly one child"));
        }
        Ok(&node.children[0])
    }

    fn node(&mut self, node_ref: &NodeRef) -> Result<()> {
        let node = node_ref.borrow();
        if matches!(
            node.class,
            C::PlainText
                | C::RawContent
                | C::DoctestBlock
                | C::BlankLine
                | C::Spaces
                | C::Emphasis
                | C::Strong
                | C::Literal
                | C::InterpretedText
                | C::Reference
                | C::Option
                | C::Comment
                | C::Transition
        ) && !node.children.is_empty()
        {
            return Err(error(&node, "unexpected children"));
        }
        match node.class {
            C::Document
            | C::BlockQuote
            | C::BulletList
            | C::EnumeratedList
            | C::FieldList
            | C::OptionList
            | C::DefinitionList
            | C::Definition
            | C::Term
            | C::Title
            | C::Attribution => {
                if node.class == C::Attribution {
                    self.write(&required(&node, "marker")?);
                }
                if node.class == C::Title {
                    self.indent += width(&node, "indent", 0)?;
                }
                self.children(&node)?;
                if node.class == C::Title {
                    self.indent -= width(&node, "indent", 0)?;
                }
            }
            C::Block => {
                let indent = width(&node, "indent", 0)?;
                self.indent += indent;
                self.children(&node)?;
                self.indent -= indent;
            }
            C::Paragraph => self.child_text(&node)?,
            C::PlainText | C::RawContent | C::DoctestBlock => {
                self.write(&required(&node, "text")?);
            }
            C::BlankLine => self.write(&"\n".repeat(width(&node, "count", 1)?)),
            C::Spaces => self.write(&" ".repeat(width(&node, "count", 0)?)),
            C::Emphasis | C::Strong | C::Literal => {
                let marker = match node.class {
                    C::Emphasis => "*",
                    C::Strong => "**",
                    _ => "``",
                };
                self.write(marker);
                self.write(&required(&node, "text")?);
                self.write(marker);
            }
            C::InterpretedText => {
                let role = node.attributes.get_str("role");
                match (role.as_deref(), node.attributes.get_str("pos").as_deref()) {
                    (Some(role), Some("prefix")) => self.write(&format!(":{role}:")),
                    (Some(_), Some("postfix")) | (None, None) => {}
                    _ => return Err(error(&node, "invalid role position")),
                }
                self.write(&format!("`{}`", required(&node, "text")?));
                if let (Some(role), Some("postfix")) =
                    (role, node.attributes.get_str("pos").as_deref())
                {
                    self.write(&format!(":{role}:"));
                }
            }
            C::Reference => self.reference(&node)?,
            C::Target => self.target(&node)?,
            C::Section => {
                let marker = required(&node, "section_marker")?;
                let len = width(&node, "marker_len", 0)?;
                if let Some(opening) = node.attributes.get_str("marker_len_opening") {
                    let len = opening
                        .parse::<usize>()
                        .map_err(|_| error(&node, "invalid opening marker length"))?;
                    self.write(&format!("{}\n", marker.repeat(len)));
                }
                let (title, body) = node
                    .children
                    .split_first()
                    .ok_or_else(|| error(&node, "missing title"))?;
                if title.borrow().class != C::Title {
                    return Err(error(&node, "expected Title as first child"));
                }
                self.node(title)?;
                self.write(&format!("{}\n", marker.repeat(len)));
                for child in body {
                    self.node(child)?;
                }
            }
            C::Transition => {
                self.write(&format!(
                    "{}\n",
                    required(&node, "marker_type")?.repeat(width(&node, "marker_len", 0)?)
                ));
            }
            C::BulletListItem | C::EnumeratedListItem | C::FieldListItem => {
                let marker = match node.class {
                    C::BulletListItem => required(&node, "marker")?,
                    C::FieldListItem => format!(":{}:", required(&node, "fieldname")?),
                    _ => {
                        let parent = node
                            .parent
                            .as_ref()
                            .and_then(|p| p.upgrade())
                            .ok_or_else(|| error(&node, "enumerated item has no parent"))?;
                        let parent = parent.borrow();
                        format!(
                            "{}{}{}",
                            required(&parent, "prefix")?,
                            required(&node, "raw_value")?,
                            required(&parent, "suffix")?
                        )
                    }
                };
                self.item_body(&node, &marker, self.only_child(&node)?, 1)?;
            }
            C::OptionListItem => {
                if node.children.len() != 2 || node.children[0].borrow().class != C::OptionGroup {
                    return Err(error(&node, "expected OptionGroup and Block children"));
                }
                let mut marker = Writer::new();
                marker.node(&node.children[0])?;
                self.item_body(&node, &marker.output, &node.children[1], 2)?;
            }
            C::OptionGroup => {
                for (index, child) in node.children.iter().enumerate() {
                    if index > 0 {
                        self.write(", ");
                    }
                    self.node(child)?;
                }
            }
            C::Option => {
                self.write(&required(&node, "option_string")?);
                if let Some(arg) = node.attributes.get_str("arg") {
                    self.write(&required(&node, "delimiter")?);
                    self.write(&arg);
                }
            }
            C::DefinitionListItem => {
                for child in &node.children {
                    match child.borrow().class {
                        C::Classifier => {
                            self.write(" : ");
                            self.node(child)?;
                        }
                        C::Definition => {
                            self.write("\n");
                            self.node(child)?;
                        }
                        _ => self.node(child)?,
                    }
                }
            }
            C::Classifier => self.children(&node)?,
            C::Directive => {
                self.write(".. ");
                if let Some(substitution) = node.attributes.get_str("substitution") {
                    self.write(&format!("|{substitution}| "));
                }
                self.write(&format!("{}::", required(&node, "directive_type")?));
                if let Some(arguments) = node.attributes.get_str("directive_arguments") {
                    self.write(&format!(" {arguments}"));
                }
                self.write("\n");
                let indent = width(&node, "indent", 0)?;
                self.indent += indent;
                self.children(&node)?;
                self.indent -= indent;
            }
            C::Comment => {
                self.write("..");
                if let Some(text) = node.attributes.get_str("text") {
                    let (first, rest) = text.split_once('\n').unwrap_or((&text, ""));
                    self.write(first);
                    if text.contains('\n') {
                        self.write("\n");
                    }
                    self.indent += width(&node, "indent", 0)?;
                    self.write(rest);
                    self.indent -= width(&node, "indent", 0)?;
                } else {
                    self.write("\n");
                }
            }
            C::Footnote | C::Citation => {
                self.write(&format!(".. [{}]", required(&node, "label")?));
                let child = self.only_child(&node)?;
                let mut content = Writer::new();
                content.node(child)?;
                if !content.output.starts_with('\n') && !content.output.is_empty() {
                    self.write(" ");
                }
                self.write(&content.output);
            }
            C::LineBlock => {
                let relative = width(&node, "indent", 0)?;
                for child in &node.children {
                    if child.borrow().class == C::Line {
                        self.write("|");
                        let mut content = Writer::new();
                        content.children(&child.borrow())?;
                        if content.output != "\n" {
                            self.write(&" ".repeat(relative + 1));
                        }
                        self.write(&content.output);
                    } else {
                        self.node(child)?;
                    }
                }
            }
            C::Line => self.children(&node)?,
            C::LiteralBlock => {
                match required(&node, "type")?.as_str() {
                    "Expanded" => self.write("::\n"),
                    "PartiallyMinimized" => self.write(" ::\n"),
                    "FullyMinimized" => {
                        if !self.output.ends_with(":\n") {
                            return Err(error(
                                &node,
                                "fully minimized literal requires preceding colon and newline",
                            ));
                        }
                        self.output.insert(self.output.len() - 1, ':');
                    }
                    value => {
                        return Err(error(
                            &node,
                            format!("invalid literal block type {value:?}"),
                        ));
                    }
                }
                self.children(&node)?;
                let indent = width(&node, "indent", 0)?;
                self.indent += indent;
                self.write(&required(&node, "text")?);
                self.indent -= indent;
            }
        }
        Ok(())
    }

    fn reference(&mut self, node: &AstNode) -> Result<()> {
        let kind = node.attributes.get_str("type");
        let name = node.attributes.get_str("refname");
        let raw = node.attributes.get_str("raw");
        let text = match kind.as_deref() {
            Some("citation" | "footnote") => format!("[{}]_", required(node, "refname")?),
            Some("sub_ref") => format!("|{}|", required(node, "refname")?),
            Some("sub_href") => format!("|{}|_", required(node, "refname")?),
            Some("sub_ahref") => format!("|{}|__", required(node, "refname")?),
            Some("simple_href") => format!("{}_", required(node, "refname")?),
            Some("simple_ahref") => format!("{}__", required(node, "refname")?),
            Some("href" | "ahref") => {
                let inner = if let Some(raw) = raw {
                    raw
                } else {
                    let text = node.attributes.get_str("reftext");
                    let destination = node
                        .attributes
                        .get_str("refuri")
                        .or_else(|| name.map(|value| format!("{value}_")));
                    match (text, destination) {
                        (Some(text), Some(destination)) => format!("{text} <{destination}>"),
                        (Some(text), None) => text,
                        (None, Some(destination)) => format!("<{destination}>"),
                        (None, None) => return Err(error(node, "reference has no text")),
                    }
                };
                let suffix = if kind.as_deref() == Some("href") {
                    "_"
                } else {
                    "__"
                };
                format!("`{inner}`{suffix}")
            }
            None => raw
                .or_else(|| {
                    node.attributes
                        .get_str("refuri")
                        .map(|uri| uri.strip_prefix("mailto:").unwrap_or(&uri).to_owned())
                })
                .or(name)
                .ok_or_else(|| error(node, "reference has no text"))?,
            Some(value) => return Err(error(node, format!("invalid reference type {value:?}"))),
        };
        self.hanging(node, &text)?;
        if let Some(finally) = node.attributes.get_str("finally") {
            self.write(&finally);
        }
        Ok(())
    }

    fn target(&mut self, node: &AstNode) -> Result<()> {
        match node.attributes.get_str("markup").as_deref() {
            Some("inline") => {
                if !node.children.is_empty() {
                    return Err(error(node, "inline target has unexpected children"));
                }
                self.write(&format!("_`{}`", required(node, "label")?));
                return Ok(());
            }
            Some("standalone_anonymous") => self.write(".. __:"),
            Some("standalone_anonymous_short") => self.write("__ "),
            None => {
                let label = node
                    .attributes
                    .get_str("raw")
                    .unwrap_or(required(node, "label")?);
                if label.contains(':') && !label.contains("\\:") {
                    self.write(&format!(".. _`{label}`:"));
                } else {
                    self.write(&format!(".. _{label}:"));
                }
            }
            Some(value) => return Err(error(node, format!("invalid target markup {value:?}"))),
        }
        self.children(node)?;
        if !self.line_start {
            self.write("\n");
        }
        Ok(())
    }
}

pub(crate) fn to_rst(node: &NodeRef) -> Result<String> {
    let mut writer = Writer::new();
    writer.node(node)?;
    Ok(writer.output)
}
