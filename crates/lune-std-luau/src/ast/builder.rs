//! Converting a `full_moon` AST into the stable node arena exposed to Luau.

use full_moon::ast::luau::{ElseIfExpression, IfExpression, TypeAssertion};
use full_moon::ast::{
    self, Assignment, Block, Call, CompoundAssignment, Do, ElseIf, Field, FunctionArgs,
    FunctionBody, FunctionCall, FunctionDeclaration, GenericFor, If, Index, LastStmt,
    LocalAssignment, LocalFunction, MethodCall, NumericFor, Parameter, Prefix, Repeat, Return,
    Suffix, TableConstructor, Var, While,
};
use full_moon::node::Node as FullMoonNode;
use full_moon::tokenizer::Position;
use full_moon::visitors::Visitor;
use mlua::prelude::*;

use super::TokenInfo;

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Span {
    pub(super) start: usize,
    pub(super) finish: usize,
}

#[derive(Debug)]
pub(super) struct AstNode {
    pub(super) kind: &'static str,
    pub(super) span: Span,
    pub(super) parent: Option<usize>,
    pub(super) children: Vec<usize>,
    pub(super) name: Option<String>,
}

#[derive(Debug)]
pub(super) struct ParsedAst {
    pub(super) source: String,
    pub(super) nodes: Vec<AstNode>,
    pub(super) tokens: Vec<TokenInfo>,
    pub(super) line_starts: Vec<usize>,
}

pub(super) fn build_ast(
    ast: &ast::Ast,
    source: &str,
    tokens: Vec<TokenInfo>,
    max_nodes: usize,
) -> LuaResult<ParsedAst> {
    let mut builder = Builder::new(source, max_nodes);
    builder.push_root();
    builder.visit_ast(ast);
    builder.finish(tokens)
}

struct Builder<'a> {
    source: &'a str,
    nodes: Vec<AstNode>,
    stack: Vec<Option<usize>>,
    max_nodes: usize,
    exceeded: bool,
}

impl<'a> Builder<'a> {
    fn new(source: &'a str, max_nodes: usize) -> Self {
        Self {
            source,
            nodes: Vec::new(),
            stack: Vec::new(),
            max_nodes,
            exceeded: false,
        }
    }

    fn push_root(&mut self) {
        self.nodes.push(AstNode {
            kind: "Chunk",
            span: Span {
                start: 0,
                finish: self.source.len(),
            },
            parent: None,
            children: Vec::new(),
            name: None,
        });
        self.stack.push(Some(0));
    }

    fn enter<N: FullMoonNode>(&mut self, kind: &'static str, node: &N) -> Option<usize> {
        let Some(start) = node.start_position().map(Position::bytes) else {
            self.stack.push(None);
            return None;
        };
        let Some(finish) = node.end_position().map(Position::bytes) else {
            self.stack.push(None);
            return None;
        };

        let start = start.min(self.source.len());
        let finish = finish.min(self.source.len()).max(start);

        if self.nodes.len() >= self.max_nodes {
            self.exceeded = true;
            self.stack.push(None);
            return None;
        }

        let parent = self.stack.iter().rev().find_map(|id| *id);
        let id = self.nodes.len();
        self.nodes.push(AstNode {
            kind,
            span: Span { start, finish },
            parent,
            children: Vec::new(),
            name: None,
        });
        if let Some(parent) = parent
            && let Some(parent_node) = self.nodes.get_mut(parent)
        {
            parent_node.children.push(id);
        }
        self.stack.push(Some(id));
        Some(id)
    }

    fn enter_named(&mut self, kind: &'static str, node: &impl FullMoonNode, name: Option<String>) {
        if let Some(id) = self.enter(kind, node)
            && let Some(entered) = self.nodes.get_mut(id)
        {
            entered.name = name;
        }
    }

    fn leave(&mut self) {
        self.stack.pop();
    }

    fn finish(self, tokens: Vec<TokenInfo>) -> LuaResult<ParsedAst> {
        if self.exceeded {
            return Err(LuaError::runtime(format!(
                "source has more than maxNodes ({}) nodes",
                self.max_nodes
            )));
        }
        if self.stack.len() != 1 {
            return Err(LuaError::runtime("internal AST stack imbalance"));
        }

        let mut line_starts = vec![0usize];
        for (offset, byte) in self.source.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push(offset + 1);
            }
        }

        Ok(ParsedAst {
            source: self.source.to_owned(),
            nodes: self.nodes,
            tokens,
            line_starts,
        })
    }
}

macro_rules! map_nodes {
    ($( $visit:ident / $end:ident => $ty:ty, $kind:literal ),* $(,)?) => {
        $(
            fn $visit(&mut self, node: &$ty) {
                self.enter($kind, node);
            }
            fn $end(&mut self, _node: &$ty) {
                self.leave();
            }
        )*
    };
}

impl Visitor for Builder<'_> {
    map_nodes! {
        visit_block / visit_block_end => Block, "Block",
        visit_local_assignment / visit_local_assignment_end => LocalAssignment, "LocalAssignment",
        visit_assignment / visit_assignment_end => Assignment, "Assignment",
        visit_compound_assignment / visit_compound_assignment_end => CompoundAssignment, "CompoundAssignment",
        visit_function_args / visit_function_args_end => FunctionArgs, "Arguments",
        visit_function_body / visit_function_body_end => FunctionBody, "FunctionBody",
        visit_parameter / visit_parameter_end => Parameter, "Parameter",
        visit_table_constructor / visit_table_constructor_end => TableConstructor, "TableConstructor",
        visit_field / visit_field_end => Field, "TableField",
        visit_if / visit_if_end => If, "If",
        visit_else_if / visit_else_if_end => ElseIf, "ElseIf",
        visit_while / visit_while_end => While, "While",
        visit_repeat / visit_repeat_end => Repeat, "Repeat",
        visit_numeric_for / visit_numeric_for_end => NumericFor, "For",
        visit_generic_for / visit_generic_for_end => GenericFor, "ForIn",
        visit_do / visit_do_end => Do, "Do",
        visit_return / visit_return_end => Return, "Return",
        visit_last_stmt / visit_last_stmt_end => LastStmt, "LastStmt",
        visit_index / visit_index_end => Index, "Index",
        visit_var / visit_var_end => Var, "Var",
        visit_prefix / visit_prefix_end => Prefix, "Prefix",
        visit_suffix / visit_suffix_end => Suffix, "Suffix",
        visit_type_assertion / visit_type_assertion_end => TypeAssertion, "TypeAssertion",
        visit_if_expression / visit_if_expression_end => IfExpression, "IfExpression",
        visit_else_if_expression / visit_else_if_expression_end => ElseIfExpression, "ElseIf",
    }

    fn visit_function_call(&mut self, node: &FunctionCall) {
        let name = function_call_name(node);
        self.enter_named("FunctionCall", node, Some(name));
    }

    fn visit_function_call_end(&mut self, _node: &FunctionCall) {
        self.leave();
    }

    fn visit_method_call(&mut self, node: &MethodCall) {
        let name = node.name().token().to_string().trim().to_owned();
        self.enter_named("MethodCall", node, Some(name));
    }

    fn visit_method_call_end(&mut self, _node: &MethodCall) {
        self.leave();
    }

    fn visit_function_declaration(&mut self, node: &FunctionDeclaration) {
        let name = node
            .name()
            .names()
            .iter()
            .last()
            .map(|name| name.token().to_string().trim().to_owned());
        self.enter_named("FunctionDeclaration", node, name);
    }

    fn visit_function_declaration_end(&mut self, _node: &FunctionDeclaration) {
        self.leave();
    }

    fn visit_local_function(&mut self, node: &LocalFunction) {
        let name = node.name().token().to_string().trim().to_owned();
        self.enter_named("LocalFunction", node, Some(name));
    }

    fn visit_local_function_end(&mut self, _node: &LocalFunction) {
        self.leave();
    }

    fn visit_expression(&mut self, node: &ast::Expression) {
        let kind = match node {
            ast::Expression::BinaryOperator { .. } => Some("BinaryOperator"),
            ast::Expression::UnaryOperator { .. } => Some("UnaryOperator"),
            ast::Expression::Parentheses { .. } => Some("Parentheses"),
            _ => None,
        };
        if let Some(kind) = kind {
            self.enter(kind, node);
        } else {
            self.stack.push(None);
        }
    }

    fn visit_expression_end(&mut self, _node: &ast::Expression) {
        self.leave();
    }
}

fn function_call_name(call: &FunctionCall) -> String {
    let mut out = call.prefix().to_string().trim().to_owned();
    for suffix in call.suffixes() {
        match suffix {
            Suffix::Index(Index::Dot { name, .. }) => {
                out.push('.');
                out.push_str(name.token().to_string().trim());
            }
            Suffix::Call(Call::MethodCall(method)) => {
                out.push(':');
                out.push_str(method.name().token().to_string().trim());
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::build_ast;
    use crate::ast::{check_depth, lex_tokens};

    fn parsed(source: &str) -> super::ParsedAst {
        let tokens = lex_tokens(source, false).expect("tokens");
        check_depth(&tokens, 256).expect("depth");
        let ast = full_moon::parse(source).expect("parse");
        build_ast(&ast, source, tokens, 1_000_000).expect("ast")
    }

    #[test]
    fn finds_calls_and_arguments() {
        let ast = parsed("local x = 1\nprint(x)\n");
        let call = ast
            .nodes
            .iter()
            .find(|node| node.kind == "FunctionCall")
            .expect("call");
        assert_eq!(call.name.as_deref(), Some("print"));
        assert!(ast.nodes.iter().any(|node| node.kind == "Arguments"));
    }

    #[test]
    fn spans_are_exact() {
        let source = "print(x)\n";
        let ast = parsed(source);
        let call = ast
            .nodes
            .iter()
            .find(|node| node.kind == "FunctionCall")
            .expect("call");
        assert_eq!(
            source.get(call.span.start..call.span.finish),
            Some("print(x)")
        );
        let parent = call.parent.expect("parent");
        assert_eq!(ast.nodes[parent].kind, "Block");
    }

    #[test]
    fn rejects_deep_nesting() {
        let source = format!("{}1{}", "(".repeat(300), ")".repeat(300));
        let tokens = lex_tokens(&source, false).expect("tokens");
        assert!(check_depth(&tokens, 32).is_err());
    }
}
