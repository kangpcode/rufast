use crate::ast;
use crate::ir::{self, IrNode};

pub fn lower(template: &ast::Template) -> ir::IrTemplate {
    ir::IrTemplate {
        nodes: template.nodes.iter().map(lower_node).collect(),
        span: template.span,
    }
}

fn lower_node(n: &ast::Node) -> IrNode {
    match n {
        ast::Node::Text { value, span } => IrNode::Text {
            value: value.clone(),
            span: *span,
        },
        ast::Node::Comment { value, span } => IrNode::Comment {
            value: value.clone(),
            span: *span,
        },
        ast::Node::Interpolation { expr, raw, span } => IrNode::Interpolation {
            expr: expr.clone(),
            raw: *raw,
            span: *span,
        },
        ast::Node::Directive(d) => IrNode::Directive(ir::IrDirective {
            kind: d.kind.clone(),
            args: d.args.clone(),
            branches: d
                .branches
                .iter()
                .map(|(c, ns)| (c.clone(), ns.iter().map(lower_node).collect()))
                .collect(),
            children: d.children.iter().map(lower_node).collect(),
            span: d.span,
        }),
        ast::Node::Component(c) => IrNode::Component(ir::IrComponent {
            name: c.name.clone(),
            attrs: c.attrs.clone(),
            children: c.children.iter().map(lower_node).collect(),
            self_closing: c.self_closing,
            span: c.span,
        }),
    }
}
