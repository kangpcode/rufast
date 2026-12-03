use rufast_compiler::{Target, compile, compile_all, compile_web};

#[test]
fn renders_text_and_interpolation() {
    let src = "Hello {{ $name }}!";
    let out = compile_web(src).unwrap();
    assert_eq!(out, "Hello {$name}!");
}

#[test]
fn strips_comments() {
    let src = "{{-- a comment --}}<Page>Hi</Page>";
    let out = compile_web(src).unwrap();
    assert_eq!(out, "<Page>Hi</Page>");
}

#[test]
fn unterminated_comment_is_error() {
    let src = "{{-- never closed";
    assert!(compile_web(src).is_err());
}

#[test]
fn renders_component() {
    let src = "<ClayButton action=\"users.store\">Save</ClayButton>";
    let out = compile_web(src).unwrap();
    assert_eq!(out, "<ClayButton action=\"users.store\">Save</ClayButton>");
}

#[test]
fn renders_if() {
    let src = "@if ($show)\nYes\n@endif";
    let out = compile_web(src).unwrap();
    println!("OUT: {:?}", out);
    assert!(out.contains("{#if $show}"));
}

#[test]
fn desktop_matches_web_and_mobile_emits_dart() {
    let src = "<Page><Heading>Hi</Heading></Page>";

    let web = compile(src, Target::Web).unwrap();
    let desktop = compile(src, Target::Desktop).unwrap();
    assert_eq!(web, desktop, "desktop output should match web");

    let mobile = compile(src, Target::Mobile).unwrap();
    assert!(mobile.contains("Widget rufastView()"));
    assert!(mobile.contains("RufastComponent(name: 'Page'"));
}

#[test]
fn compile_all_covers_every_target() {
    let out = compile_all("Hi").unwrap();
    assert_eq!(out.len(), 3);
    assert_eq!(out[0].0, Target::Web);
    assert_eq!(out[1].0, Target::Desktop);
    assert_eq!(out[2].0, Target::Mobile);
}

#[test]
fn target_parses_from_str() {
    assert_eq!("web".parse::<Target>().unwrap(), Target::Web);
    assert_eq!("mobile".parse::<Target>().unwrap(), Target::Mobile);
    assert!("nope".parse::<Target>().is_err());
}

#[test]
fn mobile_lowers_if_to_collection_if() {
    let src = "@if ($show)Yes @else No @endif";
    let out = compile(src, Target::Mobile).unwrap();
    assert!(out.contains("if (show)"), "out: {out}");
    assert!(out.contains("else"), "out: {out}");
}

#[test]
fn mobile_lowers_foreach_to_map() {
    let src = "@foreach ($items as $item)<Text>{{ $item }}</Text>@endforeach";
    let out = compile(src, Target::Mobile).unwrap();
    assert!(out.contains("...items.map((item) =>"), "out: {out}");
    assert!(out.contains("Text('${item}')"), "out: {out}");
}

#[test]
fn unclosed_component_and_directive_report_errors() {
    assert!(compile_web("<Page><Heading>Oops").is_err());
    assert!(compile_web("@if ($ok)Yes").is_err());
    assert!(compile_web("@foreach ($xs as $x)Item").is_err());
    assert!(compile_web("</Page>").is_err());
}

#[test]
fn escapes_attribute_quotes_and_handles_utf8() {
    let src = r#"<ClayButton label='a"b'>Halo Dunia 🎉 {braces}</ClayButton>"#;
    let out = compile_web(src).unwrap();
    assert!(out.contains("&quot;"), "out: {out}");
    assert!(out.contains("🎉"), "out: {out}");
}
