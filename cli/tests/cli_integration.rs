use std::fs;
use std::process::Command;

fn rufast_bin() -> &'static str {
    env!("CARGO_BIN_EXE_rufast")
}

#[test]
fn about_json_prints_package_metadata() {
    let out = Command::new(rufast_bin())
        .args(["about", "--json"])
        .output()
        .expect("run rufast about");
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).expect("valid json");
    assert_eq!(json["name"], "rufast");
    assert_eq!(json["author"], "kangpcode");
}

#[test]
fn route_list_json_contains_health_ping() {
    let out = Command::new(rufast_bin())
        .args(["route:list", "--json"])
        .output()
        .expect("run rufast route:list");
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).expect("valid json");
    let arr = json.as_array().expect("json array");
    assert!(arr.iter().any(|item| item["name"] == "health.ping"));
}

#[test]
fn doctor_json_reports_toolchain() {
    let out = Command::new(rufast_bin())
        .args(["doctor", "--json"])
        .output()
        .expect("run rufast doctor");
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).expect("valid json");
    let arr = json.as_array().expect("json array");
    assert!(arr.iter().any(|item| item["tool"] == "cargo"));
}

#[test]
fn new_and_compile_end_to_end_in_temp_dir() {
    let base = std::env::temp_dir().join(format!("rufast-e2e-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();

    let proj = base.join("demo_app");
    let new_out = Command::new(rufast_bin())
        .current_dir(&base)
        .args(["new", "demo_app", "--db", "sqlite"])
        .output()
        .expect("run rufast new");
    assert!(new_out.status.success());
    assert!(proj.join("resources/views/welcome.fast").exists());

    // Compile all targets inside the newly scaffolded project
    let compile_out = Command::new(rufast_bin())
        .current_dir(&proj)
        .args(["compile", "--target", "all", "--json"])
        .output()
        .expect("run rufast compile");
    assert!(compile_out.status.success());
    assert!(proj.join("storage/compiled/web/welcome.html").exists());
    assert!(proj.join("storage/compiled/mobile/welcome.dart").exists());
    assert!(proj.join("storage/compiled/rufast-ui.css").exists());
    assert!(proj.join("storage/compiled/rufast_theme.dart").exists());

    // Duplicate `new` must fail with non-zero exit code
    let dup_out = Command::new(rufast_bin())
        .current_dir(&base)
        .args(["new", "demo_app"])
        .output()
        .expect("run duplicate rufast new");
    assert!(!dup_out.status.success());

    let _ = fs::remove_dir_all(&base);
}
