use rufast_compiler::compile_web;

#[test]
fn renders_text_and_interpolation() {
    let src = "Hello {{ $name }}!";
    let out = compile_web(src).unwrap();
    assert_eq!(out, "Hello {$name}!");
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
