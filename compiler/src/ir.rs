use crate::ast;
use crate::span::Span;

#[derive(Debug, Clone)]
pub enum IrNode {
    Text { value: String, span: Span },
    Comment { value: String, span: Span },
    Interpolation { expr: String, raw: bool, span: Span },
    Directive(IrDirective),
    Component(IrComponent),
}

#[derive(Debug, Clone)]
pub struct IrDirective {
    pub kind: ast::DirectiveKind,
    pub args: String,
    pub branches: Vec<(Option<String>, Vec<IrNode>)>,
    pub children: Vec<IrNode>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct IrComponent {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<IrNode>,
    pub self_closing: bool,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct IrTemplate {
    pub nodes: Vec<IrNode>,
    pub span: Span,
}
