#![allow(clippy::result_large_err)]
use crate::ast::*;
use crate::span::Span;
use miette::{Diagnostic, NamedSource, SourceSpan as MSourceSpan};
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
#[error("parse error: {message}")]
pub struct ParseError {
    pub message: String,
    #[source_code]
    pub src: NamedSource<String>,
    #[label("{label}")]
    pub span: MSourceSpan,
    pub label: String,
}

pub struct Parser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    pub fn new(src: &'a str) -> Self {
        Self { src, pos: 0 }
    }

    pub fn parse(&mut self) -> Result<Template, ParseError> {
        let start = self.pos;
        let nodes = self.parse_nodes(&[])?;
        Ok(Template {
            nodes,
            span: Span::new(start, self.pos),
        })
    }

    fn remaining(&self) -> &'a str {
        &self.src[self.pos..]
    }

    fn at_end(&self) -> bool {
        self.pos >= self.src.len()
    }

    fn starts_with(&self, s: &str) -> bool {
        self.remaining().starts_with(s)
    }

    fn starts_with_any(&self, stops: &[&str]) -> bool {
        for s in stops {
            if self.starts_with(s) {
                return true;
            }
        }
        false
    }

    fn parse_nodes(&mut self, stop: &[&str]) -> Result<Vec<Node>, ParseError> {
        let mut nodes = Vec::new();
        loop {
            if self.at_end() {
                break;
            }
            if self.starts_with_any(stop) {
                break;
            }
            if let Some(node) = self.parse_node(stop)? {
                nodes.push(node);
            } else {
                // parse text
                let start = self.pos;
                let mut end = start;
                let bytes = self.src.as_bytes();
                while end < bytes.len() {
                    if bytes[end] == b'<' || bytes[end] == b'@' || bytes[end] == b'{' {
                        break;
                    }
                    end += 1;
                }
                // also stop if stop directive begins
                if end == start {
                    // avoid infinite loop: consume one UTF-8 character safely
                    let ch_len = self.src[start..]
                        .chars()
                        .next()
                        .map(|c| c.len_utf8())
                        .unwrap_or(1);
                    end = start + ch_len;
                }
                let text = self.src[start..end].to_string();
                nodes.push(Node::Text {
                    value: text,
                    span: Span::new(start, end),
                });
                self.pos = end;
            }
        }
        Ok(nodes)
    }

    fn parse_node(&mut self, _stop: &[&str]) -> Result<Option<Node>, ParseError> {
        if self.starts_with("<") {
            return Ok(Some(self.parse_component()?));
        }
        if self.starts_with("@") {
            return Ok(Some(self.parse_directive()?));
        }
        if self.starts_with("{{--") {
            return Ok(Some(self.parse_comment()?));
        }
        if self.starts_with("{{") || self.starts_with("{!!") {
            return Ok(Some(self.parse_interpolation()?));
        }
        Ok(None)
    }

    fn parse_comment(&mut self) -> Result<Node, ParseError> {
        let start = self.pos;
        // consume "{{--"
        self.pos += 4;
        let search = &self.src[self.pos..];
        let idx = search
            .find("--}}")
            .ok_or_else(|| self.err("unterminated comment", start, "expected closing '--}}'"))?;
        let value = search[..idx].trim().to_string();
        self.pos += idx + 4;
        Ok(Node::Comment {
            value,
            span: Span::new(start, self.pos),
        })
    }

    fn parse_interpolation(&mut self) -> Result<Node, ParseError> {
        let start = self.pos;
        let raw = self.starts_with("{!!");
        let (open, close) = if raw { ("{!!", "!!}") } else { ("{{", "}}") };
        // consume open
        self.pos += open.len();
        // find close
        let search = &self.src[self.pos..];
        let idx = search.find(close).ok_or_else(|| {
            self.err(
                "unterminated interpolation",
                start,
                "expected closing delimiter",
            )
        })?;
        let expr = search[..idx].trim().to_string();
        self.pos += idx + close.len();
        Ok(Node::Interpolation {
            expr,
            raw,
            span: Span::new(start, self.pos),
        })
    }

    fn parse_component(&mut self) -> Result<Node, ParseError> {
        let start = self.pos;
        // expect <
        self.pos += 1;
        // optional /
        let closing = if self.starts_with("/") {
            self.pos += 1;
            true
        } else {
            false
        };
        // read name
        let name_start = self.pos;
        while self.pos < self.src.len() {
            let c = self.src.as_bytes()[self.pos];
            if c.is_ascii_alphanumeric() || c == b'-' || c == b':' || c == b'.' {
                self.pos += 1;
            } else {
                break;
            }
        }
        let name = self.src[name_start..self.pos].to_string();
        if closing {
            while self.pos < self.src.len() && self.src.as_bytes()[self.pos] != b'>' {
                self.pos += 1;
            }
            if self.pos < self.src.len() {
                self.pos += 1;
            }
            return Err(self.err(
                &format!("unexpected closing tag </{name}>"),
                start,
                "no matching opening tag",
            ));
        }

        // parse attrs
        let mut attrs = Vec::new();
        loop {
            // skip whitespace
            while self.pos < self.src.len() && self.src.as_bytes()[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
            if self.pos >= self.src.len() {
                break;
            }
            if self.starts_with("/>") || self.starts_with(">") {
                break;
            }
            // read attr name
            let attr_start = self.pos;
            while self.pos < self.src.len() {
                let c = self.src.as_bytes()[self.pos];
                if c.is_ascii_alphanumeric() || c == b'-' || c == b':' || c == b'.' || c == b'@' {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            let attr_name = self.src[attr_start..self.pos].to_string();
            if attr_name.is_empty() {
                self.pos += 1;
                continue;
            }
            // skip ws
            while self.pos < self.src.len() && self.src.as_bytes()[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
            let mut value = String::new();
            if self.pos < self.src.len() && self.src.as_bytes()[self.pos] == b'=' {
                self.pos += 1;
                while self.pos < self.src.len()
                    && self.src.as_bytes()[self.pos].is_ascii_whitespace()
                {
                    self.pos += 1;
                }
                if self.pos < self.src.len() {
                    let q = self.src.as_bytes()[self.pos];
                    if q == b'"' || q == b'\'' {
                        self.pos += 1;
                        let val_start = self.pos;
                        while self.pos < self.src.len() && self.src.as_bytes()[self.pos] != q {
                            self.pos += 1;
                        }
                        value = self.src[val_start..self.pos].to_string();
                        if self.pos < self.src.len() {
                            self.pos += 1;
                        }
                    } else {
                        let val_start = self.pos;
                        while self.pos < self.src.len() {
                            let c = self.src.as_bytes()[self.pos];
                            if c.is_ascii_whitespace() || c == b'>' || c == b'/' {
                                break;
                            }
                            self.pos += 1;
                        }
                        value = self.src[val_start..self.pos].to_string();
                    }
                }
            } else {
                value = "true".to_string();
            }
            attrs.push((attr_name, value));
        }

        let mut self_closing = false;
        if self.starts_with("/>") {
            self.pos += 2;
            self_closing = true;
        } else if self.starts_with(">") {
            self.pos += 1;
        } else {
            // consume until >
            while self.pos < self.src.len() && self.src.as_bytes()[self.pos] != b'>' {
                self.pos += 1;
            }
            if self.pos < self.src.len() {
                self.pos += 1;
            }
        }

        let mut children = Vec::new();
        if !self_closing {
            // parse until closing tag </name>
            let close_tag = format!("</{}>", name);
            // parse nodes but stop when we see close tag
            // We'll parse nodes with a custom stop: when remaining starts with close_tag
            let mut inner_nodes = Vec::new();
            loop {
                if self.at_end() {
                    break;
                }
                if self.starts_with(&close_tag) {
                    break;
                }
                if let Some(n) = self.parse_node(&[])? {
                    inner_nodes.push(n);
                } else {
                    let start = self.pos;
                    let mut end = start;
                    let bytes = self.src.as_bytes();
                    while end < bytes.len() {
                        if bytes[end] == b'<' || bytes[end] == b'@' || bytes[end] == b'{' {
                            break;
                        }
                        end += 1;
                    }
                    if end == start {
                        let ch_len = self.src[start..]
                            .chars()
                            .next()
                            .map(|c| c.len_utf8())
                            .unwrap_or(1);
                        end = start + ch_len;
                    }
                    // check close tag at end? break handled above
                    let text = self.src[start..end].to_string();
                    inner_nodes.push(Node::Text {
                        value: text,
                        span: Span::new(start, end),
                    });
                    self.pos = end;
                }
            }
            children = inner_nodes;
            // consume close tag
            if self.starts_with(&close_tag) {
                self.pos += close_tag.len();
            } else {
                return Err(self.err(
                    &format!("unclosed component <{name}>"),
                    start,
                    &format!("expected closing </{name}>"),
                ));
            }
        }

        Ok(Node::Component(Component {
            name,
            attrs,
            children,
            self_closing,
            span: Span::new(start, self.pos),
        }))
    }

    fn parse_directive(&mut self) -> Result<Node, ParseError> {
        let start = self.pos;
        // consume @
        self.pos += 1;
        // read keyword
        let kw_start = self.pos;
        while self.pos < self.src.len() {
            let c = self.src.as_bytes()[self.pos];
            if c.is_ascii_alphabetic() {
                self.pos += 1;
            } else {
                break;
            }
        }
        let keyword = self.src[kw_start..self.pos].to_string();

        // parse args in parens if present
        let mut args = String::new();
        // skip ws
        while self.pos < self.src.len() && self.src.as_bytes()[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if self.pos < self.src.len() && self.src.as_bytes()[self.pos] == b'(' {
            self.pos += 1;
            let mut depth = 1;
            let arg_start = self.pos;
            while self.pos < self.src.len() && depth > 0 {
                let c = self.src.as_bytes()[self.pos];
                if c == b'(' {
                    depth += 1;
                } else if c == b')' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                self.pos += 1;
            }
            args = self.src[arg_start..self.pos].to_string();
            if self.pos < self.src.len() {
                self.pos += 1; // consume )
            }
        }

        let kind = match keyword.as_str() {
            "if" => DirectiveKind::If,
            "elseif" => DirectiveKind::If,
            "foreach" => DirectiveKind::Foreach,
            "forelse" => DirectiveKind::Forelse,
            "auth" => DirectiveKind::Auth,
            "guest" => DirectiveKind::Guest,
            "isset" => DirectiveKind::Isset,
            "section" => DirectiveKind::Section,
            "extends" => DirectiveKind::Extends,
            "include" => DirectiveKind::Include,
            "props" => DirectiveKind::Props,
            "slot" => DirectiveKind::Slot,
            "yield" => DirectiveKind::Yield,
            "csrf" => DirectiveKind::Csrf,
            other => DirectiveKind::Other(other.to_string()),
        };

        // Block handling for if
        if keyword == "if" {
            // parse then branch
            let mut branches = Vec::new();
            let then_nodes = self.parse_nodes(&["@elseif", "@else", "@endif"])?;
            branches.push((Some(args.clone()), then_nodes));

            // elseif chains
            while self.starts_with("@elseif") {
                // consume @elseif
                self.pos += "@elseif".len();
                // parse args
                let mut cond = String::new();
                while self.pos < self.src.len()
                    && self.src.as_bytes()[self.pos].is_ascii_whitespace()
                {
                    self.pos += 1;
                }
                if self.pos < self.src.len() && self.src.as_bytes()[self.pos] == b'(' {
                    self.pos += 1;
                    let mut depth = 1;
                    let arg_start = self.pos;
                    while self.pos < self.src.len() && depth > 0 {
                        let c = self.src.as_bytes()[self.pos];
                        if c == b'(' {
                            depth += 1;
                        } else if c == b')' {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        self.pos += 1;
                    }
                    cond = self.src[arg_start..self.pos].to_string();
                    if self.pos < self.src.len() {
                        self.pos += 1;
                    }
                }
                let body = self.parse_nodes(&["@elseif", "@else", "@endif"])?;
                branches.push((Some(cond), body));
            }

            if self.starts_with("@else") {
                self.pos += "@else".len();
                // skip optional @if? no
                let else_nodes = self.parse_nodes(&["@endif"])?;
                branches.push((None, else_nodes));
            }

            // consume @endif
            if self.starts_with("@endif") {
                self.pos += "@endif".len();
            } else {
                return Err(self.err("unclosed @if directive", start, "expected @endif"));
            }

            return Ok(Node::Directive(Directive {
                kind: DirectiveKind::If,
                args: args.clone(),
                branches,
                children: Vec::new(),
                span: Span::new(start, self.pos),
            }));
        }

        // Block handling for foreach/forelse/auth/guest/isset/section
        let block_kind = matches!(
            keyword.as_str(),
            "foreach" | "forelse" | "auth" | "guest" | "isset" | "section"
        );
        if block_kind {
            let (end_tag, empty_tag) = match keyword.as_str() {
                "foreach" => ("@endforeach", None),
                "forelse" => ("@endforelse", Some("@empty")),
                "auth" => ("@endauth", None),
                "guest" => ("@endguest", None),
                "isset" => ("@endisset", None),
                "section" => ("@endsection", None),
                _ => ("", None),
            };

            let mut children = Vec::new();
            let mut empty_children = Vec::new();
            if let Some(empty) = empty_tag {
                children = self.parse_nodes(&[empty, end_tag])?;
                if self.starts_with(empty) {
                    self.pos += empty.len();
                    empty_children = self.parse_nodes(&[end_tag])?;
                }
            } else if !end_tag.is_empty() {
                children = self.parse_nodes(&[end_tag])?;
            }
            if !end_tag.is_empty() {
                if self.starts_with(end_tag) {
                    self.pos += end_tag.len();
                } else {
                    return Err(self.err(
                        &format!("unclosed @{keyword} directive"),
                        start,
                        &format!("expected {end_tag}"),
                    ));
                }
            }

            // For forelse, store empty branch in branches
            let mut branches = Vec::new();
            if keyword == "forelse" {
                branches.push((Some(args.clone()), children.clone()));
                branches.push((None, empty_children.clone()));
            }

            let (children_final, branches_final) = if keyword == "forelse" {
                (Vec::new(), branches)
            } else {
                (children, Vec::new())
            };

            return Ok(Node::Directive(Directive {
                kind,
                args,
                branches: branches_final,
                children: children_final,
                span: Span::new(start, self.pos),
            }));
        }

        // Inline directives: extends, include, props, slot, yield, csrf
        // consume trailing newline? leave as is
        Ok(Node::Directive(Directive {
            kind,
            args,
            branches: Vec::new(),
            children: Vec::new(),
            span: Span::new(start, self.pos),
        }))
    }

    fn err(&self, message: &str, start: usize, label: &str) -> ParseError {
        ParseError {
            message: message.to_string(),
            src: NamedSource::new("template.fast", self.src.to_string()),
            span: (start, self.pos.saturating_sub(start).max(1)).into(),
            label: label.to_string(),
        }
    }
}
