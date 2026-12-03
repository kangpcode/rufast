//! Template expansion: `@include`, `@extends`, `@section`, `@yield`, `<x-…>`.
//!
//! Expansion happens on the AST before lowering, so every backend benefits.
//! Views are resolved through a [`crate::compile::ViewLoader`]. The `auth`
//! flag drives `@auth` / `@guest`.

use crate::ast::*;
use crate::compile::ViewLoader;
use crate::parser::Parser;
use std::collections::HashMap;

const MAX_DEPTH: usize = 16;

/// Expand includes, resolve inheritance/components, and evaluate auth guards.
pub fn expand_template(
    template: &Template,
    loader: &dyn ViewLoader,
    depth: usize,
    auth: bool,
) -> Template {
    if depth >= MAX_DEPTH {
        return template.clone();
    }

    // Template inheritance: @extends('layout') + @section('name') ... @endsection.
    if let Some(layout) = find_extends(&template.nodes)
        && let Some(src) = loader.load(&layout)
        && let Ok(layout_tpl) = Parser::new(&src).parse()
    {
        let sections = collect_sections(&template.nodes, loader, depth + 1, auth);
        let nodes = replace_yields(layout_tpl.nodes, &sections, loader, depth + 1, auth);
        let nodes = expand_nodes(nodes, loader, depth + 1, auth);
        return Template {
            nodes,
            span: template.span,
        };
    }

    Template {
        nodes: expand_nodes(template.nodes.clone(), loader, depth, auth),
        span: template.span,
    }
}

fn expand_nodes(nodes: Vec<Node>, loader: &dyn ViewLoader, depth: usize, auth: bool) -> Vec<Node> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Node::Directive(mut d) => {
                if matches!(d.kind, DirectiveKind::Include) {
                    if depth < MAX_DEPTH
                        && let Some(name) = parse_name(&d.args)
                        && let Some(src) = loader.load(&name)
                        && let Ok(tpl) = Parser::new(&src).parse()
                    {
                        let expanded = expand_template(&tpl, loader, depth + 1, auth);
                        out.extend(expanded.nodes);
                        continue;
                    }
                    // Keep unresolved include as-is.
                    d.children = expand_nodes(d.children, loader, depth, auth);
                    d.branches = expand_branches(d.branches, loader, depth, auth);
                    out.push(Node::Directive(d));
                } else if matches!(d.kind, DirectiveKind::Auth) {
                    if auth {
                        out.extend(expand_nodes(d.children, loader, depth, auth));
                    }
                } else if matches!(d.kind, DirectiveKind::Guest) {
                    if !auth {
                        out.extend(expand_nodes(d.children, loader, depth, auth));
                    }
                } else {
                    out.push(Node::Directive(expand_directive(d, loader, depth, auth)));
                }
            }
            Node::Component(c) => {
                if let Some(expanded) = try_expand_component(&c, loader, depth, auth) {
                    out.extend(expanded);
                } else {
                    let mut c = c;
                    c.children = expand_nodes(c.children, loader, depth, auth);
                    out.push(Node::Component(c));
                }
            }
            other => out.push(other),
        }
    }
    out
}

fn expand_branches(
    branches: Vec<(Option<String>, Vec<Node>)>,
    loader: &dyn ViewLoader,
    depth: usize,
    auth: bool,
) -> Vec<(Option<String>, Vec<Node>)> {
    branches
        .into_iter()
        .map(|(c, ns)| (c, expand_nodes(ns, loader, depth, auth)))
        .collect()
}

fn expand_directive(d: Directive, loader: &dyn ViewLoader, depth: usize, auth: bool) -> Directive {
    let mut d = d;
    d.children = expand_nodes(d.children, loader, depth, auth);
    d.branches = expand_branches(d.branches, loader, depth, auth);
    d
}

/// Resolve a user component `<x-name>` from `components/<name>.fast`.
fn try_expand_component(
    c: &Component,
    loader: &dyn ViewLoader,
    depth: usize,
    auth: bool,
) -> Option<Vec<Node>> {
    let name = c.name.strip_prefix("x-")?;
    if depth >= MAX_DEPTH {
        return None;
    }
    let src = loader.load(&format!("components/{name}"))?;
    let tpl = Parser::new(&src).parse().ok()?;
    let nodes = apply_props(tpl.nodes, &c.attrs, &c.children);
    Some(expand_nodes(nodes, loader, depth + 1, auth))
}

/// Substitute component attributes into `$prop` interpolations and `@slot`.
fn apply_props(nodes: Vec<Node>, attrs: &[(String, String)], slot: &[Node]) -> Vec<Node> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Node::Interpolation { expr, raw, span } => {
                let key = expr.trim().strip_prefix('$').unwrap_or(expr.trim());
                if let Some((_, v)) = attrs.iter().find(|(k, _)| k == key) {
                    out.push(Node::Text {
                        value: v.clone(),
                        span,
                    });
                } else {
                    out.push(Node::Interpolation { expr, raw, span });
                }
            }
            Node::Directive(mut d) => {
                if matches!(d.kind, DirectiveKind::Slot) {
                    out.extend(slot.iter().cloned());
                } else if matches!(d.kind, DirectiveKind::Props) {
                    // `@props` only declares names; nothing to emit.
                } else {
                    d.children = apply_props(d.children, attrs, slot);
                    d.branches = d
                        .branches
                        .into_iter()
                        .map(|(c, ns)| (c, apply_props(ns, attrs, slot)))
                        .collect();
                    out.push(Node::Directive(d));
                }
            }
            Node::Component(mut c) => {
                c.children = apply_props(c.children, attrs, slot);
                out.push(Node::Component(c));
            }
            other => out.push(other),
        }
    }
    out
}

fn find_extends(nodes: &[Node]) -> Option<String> {
    for n in nodes {
        if let Node::Directive(d) = n
            && matches!(d.kind, DirectiveKind::Extends)
        {
            return parse_name(&d.args);
        }
    }
    None
}

fn collect_sections(
    nodes: &[Node],
    loader: &dyn ViewLoader,
    depth: usize,
    auth: bool,
) -> HashMap<String, Vec<Node>> {
    let mut map = HashMap::new();
    for n in nodes {
        if let Node::Directive(d) = n {
            if matches!(d.kind, DirectiveKind::Section)
                && let Some(name) = parse_name(&d.args)
            {
                let body = expand_nodes(d.children.clone(), loader, depth, auth);
                map.insert(name, body);
            }
            for (_, ns) in &d.branches {
                for (k, v) in collect_sections(ns, loader, depth, auth) {
                    map.insert(k, v);
                }
            }
            for (k, v) in collect_sections(&d.children, loader, depth, auth) {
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
    auth: bool,
) -> Vec<Node> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Node::Directive(d) if matches!(d.kind, DirectiveKind::Yield) => {
                if let Some(name) = parse_name(&d.args)
                    && let Some(body) = sections.get(&name)
                {
                    out.extend(body.clone());
                    continue;
                }
                out.push(Node::Directive(d));
            }
            Node::Directive(d) => {
                out.push(Node::Directive(expand_directive(d, loader, depth, auth)))
            }
            Node::Component(mut c) => {
                c.children = replace_yields(c.children, sections, loader, depth, auth);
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
    use std::collections::HashMap;

    struct MapLoader(HashMap<String, String>);
    impl ViewLoader for MapLoader {
        fn load(&self, name: &str) -> Option<String> {
            self.0.get(name).cloned()
        }
    }

    fn loader() -> MapLoader {
        let mut m = HashMap::new();
        m.insert("header".into(), "<Heading>Hi</Heading>".into());
        m.insert("layout".into(), "<Page>@yield('content')</Page>".into());
        m.insert(
            "components/card".into(),
            "<ClayCard>@slot</ClayCard>".into(),
        );
        m.insert(
            "components/box".into(),
            "<ClayCard><Text>{{ $title }}</Text></ClayCard>".into(),
        );
        MapLoader(m)
    }

    #[test]
    fn includes_are_inlined() {
        let html =
            crate::compile::compile_web_with("<Page>@include('header')</Page>", &loader()).unwrap();
        assert!(html.contains("<Heading>Hi</Heading>"));
        assert!(!html.contains("include"));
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
    fn missing_include_is_left_unresolved() {
        let html = crate::compile::compile_web("<Page>@include('missing')</Page>").unwrap();
        assert!(html.contains("<Page>"));
    }

    #[test]
    fn component_slot_is_filled() {
        let html = crate::compile::compile_web_with("<x-card>Body</x-card>", &loader()).unwrap();
        assert!(html.contains("<ClayCard>"));
        assert!(html.contains("Body"));
        assert!(!html.contains("x-card"));
    }

    #[test]
    fn component_props_are_substituted() {
        let html =
            crate::compile::compile_web_with("<x-box title=\"Hello\" />", &loader()).unwrap();
        assert!(html.contains("Hello"));
        assert!(!html.contains("$title"));
    }

    #[test]
    fn auth_and_guest_are_evaluated() {
        let src = "@auth<Text>Secret</Text>@endauth @guest<Text>Please log in</Text>@endguest";
        let anon = crate::compile::compile_web_with(src, &loader()).unwrap();
        assert!(!anon.contains("Secret"));
        assert!(anon.contains("Please log in"));

        let logged_in = crate::compile::compile_web_with_auth(src, &loader(), true).unwrap();
        assert!(logged_in.contains("Secret"));
        assert!(!logged_in.contains("Please log in"));
    }
}
