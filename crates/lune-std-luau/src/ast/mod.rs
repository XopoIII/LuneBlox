//! Lossless Luau parsing and a small query API over the AST.
//!
//! The API is intentionally generic: rules and tools get stable node kinds, byte
//! spans, source text, parent/child links and tokens. It does not expose
//! `full_moon` types to Luau, so the API can survive parser changes.

use std::sync::Arc;

use full_moon::LuaVersion;
use full_moon::tokenizer::{Lexer, LexerResult, TokenKind, TokenType};
use mlua::prelude::*;

mod builder;

use builder::{AstNode, ParsedAst, Span, build_ast};

/// The query API version. Additive changes keep this value; breaking changes bump it.
pub(crate) const AST_VERSION: u32 = 1;

const DEFAULT_MAX_DEPTH: usize = 256;
const DEFAULT_MAX_NODES: usize = 1_000_000;

const KEYWORDS: &[&str] = &[
    "and", "break", "continue", "do", "else", "elseif", "end", "export", "false", "for",
    "function", "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true",
    "type", "until", "while",
];

#[derive(Debug)]
struct TokenInfo {
    kind: &'static str,
    text: String,
    span: Span,
    line: usize,
    column: usize,
}

#[derive(Debug, Clone)]
struct ParseOptions {
    include_comments: bool,
    max_depth: usize,
    max_nodes: usize,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            include_comments: false,
            max_depth: DEFAULT_MAX_DEPTH,
            max_nodes: DEFAULT_MAX_NODES,
        }
    }
}

impl ParseOptions {
    fn from_lua(value: Option<LuaTable>) -> LuaResult<Self> {
        let Some(table) = value else {
            return Ok(Self::default());
        };

        let mut options = Self::default();
        if let Some(include_comments) = table.get::<Option<bool>>("includeComments")? {
            options.include_comments = include_comments;
        }
        if let Some(max_depth) = table.get::<Option<usize>>("maxDepth")? {
            if max_depth == 0 {
                return Err(LuaError::runtime("maxDepth must be greater than zero"));
            }
            options.max_depth = max_depth;
        }
        if let Some(max_nodes) = table.get::<Option<usize>>("maxNodes")? {
            if max_nodes == 0 {
                return Err(LuaError::runtime("maxNodes must be greater than zero"));
            }
            options.max_nodes = max_nodes;
        }
        Ok(options)
    }
}

/// A parsed Luau file. Returned by `luau.parse`.
#[derive(Debug, Clone)]
pub(crate) struct Ast {
    inner: Arc<ParsedAst>,
}

/// A node in a parsed Luau file.
#[derive(Debug, Clone)]
pub(crate) struct Node {
    inner: Arc<ParsedAst>,
    id: usize,
}

/// Parse Luau source into an `Ast`.
pub(crate) fn parse(
    lua: &Lua,
    (source, options): (LuaString, Option<LuaTable>),
) -> LuaResult<LuaAnyUserData> {
    let source = std::str::from_utf8(&source.as_bytes())
        .map_err(|_| LuaError::runtime("source is not valid UTF-8"))?
        .to_owned();
    let options = ParseOptions::from_lua(options)?;
    let tokens = lex_tokens(&source, options.include_comments)?;
    check_depth(&tokens, options.max_depth)?;

    let result = full_moon::parse_fallible(&source, LuaVersion::luau());
    let errors: Vec<String> = result.errors().iter().map(ToString::to_string).collect();
    if !errors.is_empty() {
        return Err(LuaError::runtime(format_parse_errors(&errors)));
    }

    let ast = result.into_ast();
    let parsed = build_ast(&ast, &source, tokens, options.max_nodes)?;
    lua.create_userdata(Ast {
        inner: Arc::new(parsed),
    })
}

impl Ast {
    fn tokens(&self, lua: &Lua) -> LuaResult<LuaTable> {
        let table = lua.create_table()?;
        for token in &self.inner.tokens {
            table.raw_push(token_table(lua, token)?)?;
        }
        Ok(table)
    }

    fn root(&self, lua: &Lua) -> LuaResult<LuaAnyUserData> {
        node_handle(lua, &self.inner, 0)
    }

    fn find_all(&self, lua: &Lua, predicate: &LuaFunction) -> LuaResult<LuaTable> {
        let table = lua.create_table()?;
        for id in 0..self.inner.nodes.len() {
            let handle = node_handle(lua, &self.inner, id)?;
            let value = predicate.call::<LuaValue>(handle)?;
            if is_truthy(&value) {
                table.raw_push(node_handle(lua, &self.inner, id)?)?;
            }
        }
        Ok(table)
    }

    fn node_at(&self, lua: &Lua, offset: usize) -> LuaResult<Option<LuaAnyUserData>> {
        if offset > self.inner.source.len() {
            return Ok(None);
        }

        let mut best: Option<usize> = None;
        let mut stack = vec![0usize];
        while let Some(id) = stack.pop() {
            let Some(node) = self.inner.nodes.get(id) else {
                continue;
            };
            if contains(node.span, offset) {
                if best.is_none_or(|current| {
                    let width = node.span.finish.saturating_sub(node.span.start);
                    let current_width = self
                        .inner
                        .nodes
                        .get(current)
                        .map_or(usize::MAX, |n| n.span.finish.saturating_sub(n.span.start));
                    width <= current_width
                }) {
                    best = Some(id);
                }
                stack.extend(node.children.iter().rev().copied());
            }
        }

        best.map_or(Ok(None), |id| Ok(Some(node_handle(lua, &self.inner, id)?)))
    }

    fn line_col(&self, offset: usize) -> LuaResult<(usize, usize)> {
        if offset > self.inner.source.len() {
            return Err(LuaError::runtime(format!(
                "offset {offset} is past the end of the source"
            )));
        }
        let line = self
            .inner
            .line_starts
            .partition_point(|start| *start <= offset)
            .saturating_sub(1);
        let line_start = self
            .inner
            .line_starts
            .get(line)
            .copied()
            .unwrap_or_default();
        Ok((line + 1, offset.saturating_sub(line_start) + 1))
    }

    fn offset(&self, line: usize, column: usize) -> LuaResult<usize> {
        if line == 0 || line > self.inner.line_starts.len() {
            return Err(LuaError::runtime(format!("line {line} is out of range")));
        }
        let start = self
            .inner
            .line_starts
            .get(line - 1)
            .copied()
            .unwrap_or_default();
        let finish = self
            .inner
            .line_starts
            .get(line)
            .copied()
            .unwrap_or(self.inner.source.len());
        Ok((start + column.saturating_sub(1)).min(finish))
    }
}

impl Node {
    #[expect(
        clippy::indexing_slicing,
        reason = "the node id comes from this AST and is always valid"
    )]
    fn node(&self) -> &AstNode {
        &self.inner.nodes[self.id]
    }

    fn text(&self) -> &str {
        let span = self.node().span;
        self.inner.source.get(span.start..span.finish).unwrap_or("")
    }

    fn span_table(&self, lua: &Lua) -> LuaResult<LuaTable> {
        let table = lua.create_table()?;
        table.set("start", self.node().span.start)?;
        table.set("finish", self.node().span.finish)?;
        Ok(table)
    }

    fn parent_handle(&self, lua: &Lua) -> LuaResult<Option<LuaAnyUserData>> {
        self.node()
            .parent
            .map(|id| node_handle(lua, &self.inner, id))
            .transpose()
    }

    fn children_handles(&self, lua: &Lua) -> LuaResult<LuaTable> {
        let table = lua.create_table()?;
        for id in &self.node().children {
            table.raw_push(node_handle(lua, &self.inner, *id)?)?;
        }
        Ok(table)
    }

    fn arguments_handles(&self, lua: &Lua) -> LuaResult<Option<LuaTable>> {
        let Some(arguments) = self.find_arguments() else {
            return Ok(None);
        };

        let table = lua.create_table()?;
        let Some(node) = self.inner.nodes.get(arguments) else {
            return Ok(None);
        };
        for id in &node.children {
            table.raw_push(node_handle(lua, &self.inner, *id)?)?;
        }
        Ok(Some(table))
    }

    fn find_arguments(&self) -> Option<usize> {
        let mut stack = vec![self.id];
        while let Some(id) = stack.pop() {
            let Some(node) = self.inner.nodes.get(id) else {
                continue;
            };
            for child in &node.children {
                let Some(child_node) = self.inner.nodes.get(*child) else {
                    continue;
                };
                if child_node.kind == "Arguments" {
                    return Some(*child);
                }
                stack.push(*child);
            }
        }
        None
    }

    fn line_col(&self) -> (usize, usize) {
        let span = self.node().span;
        let line = self
            .inner
            .line_starts
            .partition_point(|start| *start <= span.start)
            .saturating_sub(1);
        let line_start = self
            .inner
            .line_starts
            .get(line)
            .copied()
            .unwrap_or_default();
        (line + 1, span.start.saturating_sub(line_start) + 1)
    }
}

impl LuaUserData for Ast {
    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("tokens", |lua, this, ()| this.tokens(lua));
        methods.add_method("root", |lua, this, ()| this.root(lua));
        methods.add_method("findAll", |lua, this, predicate: LuaFunction| {
            this.find_all(lua, &predicate)
        });
        methods.add_method("nodeAt", |lua, this, offset: usize| {
            this.node_at(lua, offset)
        });
        methods.add_method("lineCol", |_, this, offset: usize| this.line_col(offset));
        methods.add_method("offset", |_, this, (line, column): (usize, usize)| {
            this.offset(line, column)
        });
    }
}

impl LuaUserData for Node {
    fn add_fields<F: LuaUserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("kind", |_, this| Ok(this.node().kind));
        fields.add_field_method_get("span", |lua, this| this.span_table(lua));
        fields.add_field_method_get("line", |_, this| Ok(this.line_col().0));
        fields.add_field_method_get("column", |_, this| Ok(this.line_col().1));
        fields.add_field_method_get("name", |_, this| Ok(this.node().name.clone()));
        fields.add_field_method_get("parent", |lua, this| this.parent_handle(lua));
    }

    fn add_methods<M: LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("text", |_, this, ()| Ok(this.text().to_owned()));
        methods.add_method("children", |lua, this, ()| this.children_handles(lua));
        methods.add_method("arguments", |lua, this, ()| this.arguments_handles(lua));
    }
}

fn node_handle(lua: &Lua, inner: &Arc<ParsedAst>, id: usize) -> LuaResult<LuaAnyUserData> {
    lua.create_userdata(Node {
        inner: Arc::clone(inner),
        id,
    })
}

fn token_table(lua: &Lua, token: &TokenInfo) -> LuaResult<LuaTable> {
    let table = lua.create_table()?;
    table.set("kind", token.kind)?;
    table.set("text", token.text.clone())?;
    table.set("line", token.line)?;
    table.set("column", token.column)?;

    let span = lua.create_table()?;
    span.set("start", token.span.start)?;
    span.set("finish", token.span.finish)?;
    table.set("span", span)?;
    Ok(table)
}

fn is_truthy(value: &LuaValue) -> bool {
    !matches!(value, LuaValue::Nil | LuaValue::Boolean(false))
}

fn contains(span: Span, offset: usize) -> bool {
    span.start <= offset && offset <= span.finish
}

fn lex_tokens(source: &str, include_comments: bool) -> LuaResult<Vec<TokenInfo>> {
    let tokens = match Lexer::new(source, LuaVersion::luau()).collect() {
        LexerResult::Ok(tokens) | LexerResult::Recovered(tokens, _) => tokens,
        LexerResult::Fatal(errors) => {
            let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
            return Err(LuaError::runtime(format_parse_errors(&messages)));
        }
    };

    let mut out = Vec::new();
    for token in tokens {
        let kind = match token.token_kind() {
            TokenKind::Whitespace | TokenKind::Eof | TokenKind::Shebang => continue,
            TokenKind::SingleLineComment | TokenKind::MultiLineComment => {
                if !include_comments {
                    continue;
                }
                "comment"
            }
            TokenKind::Identifier => "name",
            TokenKind::Number => "number",
            TokenKind::StringLiteral | TokenKind::InterpolatedString => "string",
            TokenKind::Symbol => {
                let is_keyword = match token.token_type() {
                    TokenType::Symbol { symbol } => {
                        let text = symbol.to_string();
                        KEYWORDS.contains(&text.as_str())
                    }
                    _ => false,
                };
                if is_keyword { "keyword" } else { "symbol" }
            }
            _ => "symbol",
        };

        let span = Span {
            start: token.start_position().bytes(),
            finish: token.end_position().bytes(),
        };
        let text = source.get(span.start..span.finish).unwrap_or("").to_owned();
        out.push(TokenInfo {
            kind,
            text,
            span,
            line: token.start_position().line(),
            column: token.start_position().character(),
        });
    }
    Ok(out)
}

fn check_depth(tokens: &[TokenInfo], max_depth: usize) -> LuaResult<()> {
    let mut depth = 0usize;
    for token in tokens {
        if token.kind != "symbol" {
            continue;
        }
        match token.text.as_str() {
            "(" | "[" | "{" => {
                depth += 1;
                if depth > max_depth {
                    return Err(LuaError::runtime(format!(
                        "source nesting exceeds maxDepth ({max_depth})"
                    )));
                }
            }
            ")" | "]" | "}" => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    Ok(())
}

fn format_parse_errors(errors: &[String]) -> String {
    match errors {
        [] => "source could not be parsed".to_owned(),
        [first] => first.clone(),
        [first, rest @ ..] => format!("{first} (and {} more)", rest.len()),
    }
}
