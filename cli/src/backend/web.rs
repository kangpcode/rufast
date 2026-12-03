use crate::ir::{IrNode, IrTemplate};

pub struct WebBackend;

impl WebBackend {
    pub fn render(template: &IrTemplate) -> String {
        let mut out = String::new();
        for n in &template.nodes {
            render_node(n, &mut out);
        }
        out
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn esc_attr(s: &str) -> String {
    esc(s).replace('"', "&quot;")
}

fn render_node(node: &IrNode, out: &mut String) {
    match node {
        IrNode::Text { value, .. } => out.push_str(&esc(value)),
        IrNode::Comment { .. } => {}
        IrNode::Interpolation { expr, raw, .. } => {
            if *raw {
                out.push_str(&format!("{{!! {} !!}}", expr));
            } else {
                out.push_str(&format!("{{{}}}", expr));
            }
        }
        IrNode::Directive(d) => {
            use crate::ast::DirectiveKind;
            match d.kind {
                DirectiveKind::If => {
                    for (cond, body) in &d.branches {
                        match cond {
                            Some(c) => out.push_str(&format!("{{#if {}}} ", c)),
                            None => out.push_str("{:else} "),
                        }
                        for n in body {
                            render_node(n, out);
                        }
                    }
                    out.push_str("{/if}");
                }
                DirectiveKind::Foreach => {
                    out.push_str(&format!("{{#each {}}} ", d.args));
                    for n in &d.children {
                        render_node(n, out);
                    }
                    out.push_str("{/each}");
                }
                DirectiveKind::Forelse => {
                    // branches: first then, second empty
                    if let Some((Some(cond), body)) = d.branches.first() {
                        out.push_str(&format!("{{#each {}}} ", cond));
                        for n in body {
                            render_node(n, out);
                        }
                    }
                    if let Some((_, body)) = d.branches.get(1) {
                        out.push_str("{:else} ");
                        for n in body {
                            render_node(n, out);
                        }
                    }
                    out.push_str("{/each}");
                }
                DirectiveKind::Auth => {
                    out.push_str("<!-- auth -->");
                    for n in &d.children {
                        render_node(n, out);
                    }
                }
                DirectiveKind::Guest => {
                    out.push_str("<!-- guest -->");
                    for n in &d.children {
                        render_node(n, out);
                    }
                }
                DirectiveKind::Isset => {
                    out.push_str(&format!("{{#if {}}} ", d.args));
                    for n in &d.children {
                        render_node(n, out);
                    }
                    out.push_str("{/if}");
                }
                DirectiveKind::Section => {
                    out.push_str(&format!("<!-- section {} -->", d.args));
                    for n in &d.children {
                        render_node(n, out);
                    }
                }
                DirectiveKind::Extends => {
                    out.push_str(&format!("<!-- extends {} -->", d.args));
                }
                DirectiveKind::Include => {
                    out.push_str(&format!("<!-- include {} -->", d.args));
                }
                DirectiveKind::Props => {
                    out.push_str(&format!("<!-- props {} -->", d.args));
                }
                DirectiveKind::Slot => {
                    out.push_str(&format!("<!-- slot {} -->", d.args));
                }
                DirectiveKind::Yield => {
                    out.push_str(&format!("{{{{yield {}}}}}", d.args));
                }
                DirectiveKind::Csrf => {
                    out.push_str("<input type=\"hidden\" name=\"_token\" value=\"__RF_CSRF__\" />");
                }
                DirectiveKind::Other(ref s) => {
                    let s = s.clone();
                    out.push_str(&format!("<!-- directive {} -->", s));
                }
            }
        }
        IrNode::Component(c) => {
            let attrs: String = c
                .attrs
                .iter()
                .map(|(k, v)| format!(" {}=\"{}\"", k, esc_attr(v)))
                .collect();
            if c.self_closing {
                out.push_str(&format!("<{}{} />", c.name, attrs));
            } else {
                out.push_str(&format!("<{}{}>", c.name, attrs));
                for n in &c.children {
                    render_node(n, out);
                }
                out.push_str(&format!("</{}>", c.name));
            }
        }
    }
}
