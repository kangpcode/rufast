//! Template expansion: `@include`, `@extends`, `@section`, `@yield`.
//!
//! Expansion happens on the AST before lowering, so every backend benefits.
//! Views are resolved through a [`crate::compile::ViewLoader`].

use crate::ast::*;
use crate::compile::ViewLoader;
use crate::parser::Parser;
use std::collections::HashMap;

const MAX_DEPTH: usize = 16;

/// Expand includes and resolve template inheritance.
pub fn expand_template(template: &Template, loader: &dyn ViewLoader, depth: usize) -> Template {
    if depth >= MAX_DEPTH {
        return template.clone();
    }

    // Template inheritance: @extends('layout') + @section('name') ... @endsection.
    if let Some(layout) = find_extends(&template.nodes) {
        if let Some(src) = loader.load(&layout) {
            if let Ok(layout_tpl) = Parser::new(&src).parse() {
                let sections = collect_sections(&template.nodes, loader, depth + 1);
                let nodes = replace_yields(layout_tpl.nodes, &sections, loader, depth + 1);
                let nodes = expand_nodes(nodes, loader, depth + 1);
                return Template {
                    nodes,
                    span: template.span,
                };
            }
        }
    }

    Template {
        nodes: expand_nodes(template.nodes.clone(), loader, depth),
        span: template.span,
    }
}

fn expand_nodes(nodes: Vec<Node>, loader: &dyn ViewLoader, depth: usize) -> Vec<Node> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Node::Directive(mut d) => {
                if matches!(d.kind, DirectiveKind::Include) {
                    if let Some(name) = parse_name(&d.args) {
                        if depth < MAX_DEPTH {
                            if let Some(src) = loader.load(&name) {
                                if let Ok(tpl) = Parser::new(&src).parse() {
                                    let expanded =
                                        expand_template(&tpl, loader, depth + 1);
                                    out.extend(expanded.nodes);
                                    continue;
                                }
                            }
                        }
                    }
                    // Keep unresolved include as-is.
                    d.children = expand_nodes(d.children, loader, depth);
                    d.branches = d
                        .branches
                        .into_iter()
                        .map(|(c, ns)| (c, expand_nodes(ns, loader, depth)))
                        .collect();
                    out.push(Node::Directive(d));
                } else {
                    out.push(Node::Directive(expand_directive(d, loader, depth)));
                }
            }
            Node::Component(mut c) => {
                c.children = expand_nodes(c.children, loader, depth);
                out.push(Node::Component(c));
            }
            other => out.push(other),
        }
    }
    out
}

fn expand_directive(d: Directive, loader: &dyn ViewLoader, depth: usize) -> Directive {
    let mut d = d;
    d.children = expand_nodes(d.children, loader, depth);
    d.branches = d
        .branches
        .into_iter()
        .map(|(c, ns)| (c, expand_nodes(ns, loader, depth)))
        .collect();
    d
}

fn find_extends(nodes: &[Node]) -> Option<String> {
    for n in nodes {
        if let Node::Directive(d) = n {
            if matches!(d.kind, DirectiveKind::Extends) {
                return parse_name(&d.args);
            }
        }
    }
    None
}

fn collect_sections(
    nodes: &[Node],
    loader: &dyn ViewLoader,
    depth: usize,
) -> HashMap<String, Vec<Node>> {
    let mut map = HashMap::new();
    for n in nodes {
        if let Node::Directive(d) = n {
            if matches!(d.kind, DirectiveKind::Section) {
                if let Some(name) = parse_name(&d.args) {
                    let body = expand_nodes(d.children.clone(), loader, depth);
                    map.insert(name, body);
                }
            }
            for (_, ns) in &d.branches {
                for (k, v) in collect_sections(ns, loader, depth) {
                    map.insert(k, v);
                }
            }
            for (k, v) in collect_sections(&d.children, loader, depth) {
                map.insert(k, v);
            }
        }
    }
    map
}

fn replace_yields(
    nodes: Vec<Node>,
    sections: &HashMap<String, Vec<Node>>,
    loader: &dyn ViewLoader,
    depth: usize,
) -> Vec<Node> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Node::Directive(d) if matches!(d.kind, DirectiveKind::Yield) => {
                if let Some(name) = parse_name(&d.args) {
                    if let Some(body) = sections.get(&name) {
                        out.extend(body.clone());
                        continue;
                    }
                }
                out.push(Node::Directive(d));
            }
            Node::Directive(d) => out.push(Node::Directive(expand_directive(d, loader, depth))),
            Node::Component(mut c) => {
                c.children = replace_yields(c.children, sections, loader, depth);
                out.push(Node::Component(c));
            }
            other => out.push(other),
        }
    }
    out
}

/// Parse a quoted or bare name from directive args: `'header'` / `"header"` / `header`.
fn parse_name(args: &str) -> Option<String> {
    let a = args.trim();
    let a = a
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .or_else(|| a.strip_prefix('"').and_then(|s| s.strip_suffix('"')))
        .unwrap_or(a);
    let a = a.trim();
    if a.is_empty() {
        None
    } else {
        Some(a.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compile::FsViewLoader;
    use std::path::PathBuf;

    struct MapLoader(HashMap<String, String>);
    impl ViewLoader for MapLoader {
        fn load(&self, name: &str) -> Option<String> {
            self.0.get(name).cloned()
        }
    }

    fn loader() -> MapLoader {
        let mut m = HashMap::new();
        m.insert("header".into(), "<Heading>Hi</Heading>".into());
        m.insert(
            "layout".into(),
            "<Page>@yield('content')</Page>".into(),
        );
        MapLoader(m)
    }

    #[test]
    fn includes_are_inlined() {
        let t = Parser::new("<Page>@include('header')</Page>").parse().unwrap();
        let out = expand_template(&t, &loader(), 0);
        let html = crate::compile::compile_web_with(
            "<Page>@include('header')</Page>",
            &loader(),
        )
        .unwrap();
        assert!(html.contains("<Heading>Hi</Heading>"));
        assert!(!html.contains("include"));
        let _ = out;
    }

    #[test]
    fn extends_and_sections_merge() {
        let src = "@extends('layout')\n@section('content')<Text>Body</Text>@endsection";
        let html = crate::compile::compile_web_with(src, &loader()).unwrap();
        assert!(html.contains("<Page>"));
        assert!(html.contains("<Text>Body</Text>"));
        assert!(!html.contains("yield"));
    }

    #[test]
    fn default_fs_loader_is_used_by_compile_web() {
        // No views dir in test cwd -> include stays unresolved but does not panic.
        let html = crate::compile::compile_web("<Page>@include('missing')</Page>").unwrap();
        assert!(html.contains("<Page>"));
        let _ = FsViewLoader::new(PathBuf::from("resources/views"));
    }
}