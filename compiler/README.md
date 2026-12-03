# rufast-compiler

Compiler for the `.fast` template language of the [Rufast](https://github.com/kangpcode/rufast) framework.

Pipeline: **Lexer/Parser → AST → IR → Backend** (`Web`, `Desktop`, `Mobile`).

- Hand-written parser (`winnow`-style, recovery-friendly) with source spans and `miette` diagnostics.
- Safe mini expression language (`$var`, `$a->b`, `$a['k']`, literals, comparisons).
- Directives: `@if/@foreach/@forelse/@auth/@guest/@isset/@section/@extends/@include/@props/@slot/@yield/@csrf`.
- Components: `<x-name />` plus universal components (`<Page>`, `<ClayButton>`, …).
- Backends: Web (HTML), Desktop (shares Web output for Tauri), Mobile (Dart widget codegen).

```rust
let html = rufast_compiler::compile_web("<Page><Heading>Hi</Heading></Page>")?;
let dart = rufast_compiler::compile(src, rufast_compiler::Target::Mobile)?;
```

License: MIT OR Apache-2.0.