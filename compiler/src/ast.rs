use crate::span::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Text { value: String, span: Span },
    Comment { value: String, span: Span },
    Interpolation { expr: String, raw: bool, span: Span },
    Directive(Directive),
    Component(Component),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Directive {
    pub kind: DirectiveKind,
    pub args: String,
    pub branches: Vec<(Option<String>, Vec<Node>)>,
    pub children: Vec<Node>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DirectiveKind {
    If,
    Foreach,
    Forelse,
    Auth,
    Guest,
    Isset,
    Section,
    Extends,
    Include,
    Props,
    Slot,
    Yield,
    Csrf,
    Other(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
    pub self_closing: bool,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Template {
    pub nodes: Vec<Node>,
    pub span: Span,
}
