use clap::{Parser, Subcommand};
use rufast::{AppConfig, Ctx, Tokens, init as init_core};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Parser, Debug)]
#[command(name = "rufast", version, about = "Rufast Framework by kangpcode")]
struct Cli {
    #[arg(long, global = true)]
    verbose: bool,
    #[arg(long, global = true)]
    quiet: bool,
    #[arg(long, global = true)]
    no_ansi: bool,
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Clone, Copy)]
struct Opts {
    verbose: bool,
    quiet: bool,
    no_ansi: bool,
    json: bool,
}

impl Opts {
    fn log(&self, msg: &str) {
        if !self.quiet && !self.json {
            println!("{msg}");
        }
    }

    fn debug(&self, msg: &str) {
        if self.verbose && !self.quiet && !self.json {
            println!("[verbose] {msg}");
        }
    }
}

#[derive(Subcommand, Debug)]
enum Commands {
    #[command(name = "new", alias = "create-project", alias = "create")]
    New {
        name: String,
        #[arg(long)]
        db: Option<String>,
        #[arg(long = "target", alias = "targets", default_value = "all")]
        target: Option<String>,
        #[arg(long, default_value = "fast")]
        ui: String,
    },
    #[command(name = "libs:install")]
    LibsInstall,
    #[command(name = "libs:add")]
    LibsAdd {
        pkg: String,
    },
    #[command(name = "libs:clean")]
    LibsClean {
        #[arg(long)]
        force: bool,
    },
    About,
    Doctor,
    #[command(name = "make:model")]
    MakeModel {
        name: String,
        #[arg(short = 'm')]
        migration: bool,
        #[arg(long)]
        force: bool,
    },
    #[command(name = "make:controller")]
    MakeController {
        name: String,
        #[arg(long)]
        resource: bool,
        #[arg(long)]
        force: bool,
    },
    #[command(name = "make:view")]
    MakeView {
        name: String,
        #[arg(long)]
        force: bool,
    },
    #[command(name = "make:component")]
    MakeComponent {
        name: String,
        #[arg(long)]
        force: bool,
    },
    #[command(name = "make:migration")]
    MakeMigration {
        name: String,
        #[arg(long)]
        force: bool,
    },
    #[command(name = "make:middleware")]
    MakeMiddleware {
        name: String,
        #[arg(long)]
        force: bool,
    },
    #[command(name = "make:seeder")]
    MakeSeeder {
        name: String,
        #[arg(long)]
        force: bool,
    },
    #[command(name = "make:request")]
    MakeRequest {
        name: String,
        #[arg(long)]
        force: bool,
    },
    Migrate,
    #[command(name = "migrate:fresh")]
    MigrateFresh {
        #[arg(long)]
        seed: bool,
        #[arg(long)]
        force: bool,
    },
    #[command(name = "route:list")]
    RouteList,
    #[command(name = "key:generate")]
    KeyGenerate,
    #[command(name = "db:seed")]
    DbSeed,
    #[command(name = "compile")]
    Compile {
        #[arg(long)]
        target: Option<String>,
    },
    #[command(name = "dev:web")]
    DevWeb,
    Serve {
        #[arg(long)]
        host: Option<String>,
        #[arg(long)]
        port: Option<u16>,
    },
    #[command(name = "dev:desktop")]
    DevDesktop,
    #[command(name = "dev:mobile")]
    DevMobile,
    #[command(name = "build:web")]
    BuildWeb {
        #[arg(long)]
        embed: bool,
    },
    #[command(name = "build:desktop")]
    BuildDesktop,
    #[command(name = "build:mobile")]
    BuildMobile {
        #[arg(long)]
        apk: bool,
        #[arg(long)]
        aab: bool,
        #[arg(long)]
        ipa: bool,
    },
    #[command(name = "build")]
    Build {
        #[arg(long)]
        all: bool,
    },
    Update {
        #[arg(long)]
        check: bool,
        #[arg(long)]
        cli: bool,
    },
}

fn main() {
    let cli = Cli::parse();
    let opts = Opts {
        verbose: cli.verbose,
        quiet: cli.quiet,
        no_ansi: cli.no_ansi,
        json: cli.json,
    };
    let code = match cli.command {
        None => {
            if opts.json {
                println!(
                    "{}",
                    serde_json::json!({
                        "name": "rufast",
                        "version": env!("CARGO_PKG_VERSION"),
                        "author": "kangpcode",
                    })
                );
            } else {
                opts.log("Rufast Framework by kangpcode");
            }
            0
        }
        Some(cmd) => handle(cmd, opts),
    };
    if code != 0 {
        std::process::exit(code);
    }
}

fn handle(cmd: Commands, opts: Opts) -> i32 {
    let _ = opts.no_ansi;
    match cmd {
        Commands::About => {
            if opts.json {
                println!(
                    "{}",
                    serde_json::json!({
                        "name": "rufast",
                        "version": env!("CARGO_PKG_VERSION"),
                        "author": "kangpcode",
                        "repository": env!("CARGO_PKG_REPOSITORY"),
                    })
                );
            } else {
                opts.log(&format!(
                    "Rufast Framework v{} by kangpcode",
                    env!("CARGO_PKG_VERSION")
                ));
            }
            0
        }
        Commands::New {
            name,
            db,
            target,
            ui,
        } => {
            let db = db.unwrap_or_else(|| "sqlite".into());
            let targets = match parse_targets(target.as_deref().unwrap_or("all")) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("{e}");
                    return 2;
                }
            };
            opts.debug(&format!(
                "Scaffolding project '{name}' with db '{db}' and targets {:?}",
                targets
            ));
            match scaffold_project(&name, &db, &targets, &ui) {
                Ok(()) => {
                    if opts.json {
                        println!(
                            "{}",
                            serde_json::json!({
                                "created": name,
                                "database": db,
                                "targets": targets,
                            })
                        );
                    } else {
                        opts.log(&format!(
                            "Created project '{name}' (db: {db}, targets: {})",
                            targets.join(",")
                        ));
                    }
                    0
                }
                Err(e) => {
                    eprintln!("{e}");
                    1
                }
            }
        }
        Commands::LibsInstall => handle_libs_install(opts),
        Commands::LibsAdd { pkg } => {
            if tool_version("cargo").is_some() {
                opts.log(&format!("-> cargo add {pkg}"));
                if run_status("cargo", &["add", &pkg]) {
                    0
                } else {
                    1
                }
            } else {
                eprintln!("cargo missing; cannot add {pkg}");
                1
            }
        }
        Commands::LibsClean { force } => {
            if !force && !is_ci() && !confirm("Remove libs/crates, libs/js and libs/dart?") {
                opts.log("Aborted.");
                return 0;
            }
            let mut failed = false;
            for dir in ["libs/crates", "libs/js", "libs/dart"] {
                match fs::remove_dir_all(dir) {
                    Ok(()) => opts.log(&format!("Removed {dir}")),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => {
                        eprintln!("cannot remove {dir}: {e}");
                        failed = true;
                    }
                }
            }
            i32::from(failed)
        }
        Commands::Doctor => handle_doctor(opts),
        Commands::MakeModel {
            name,
            migration,
            force,
        } => {
            let snake = to_snake(&name);
            let path = format!("core/src/models/{snake}.rs");
            let mut code = write_stub(
                &path,
                &format!("// Model: {name}\n#[derive(Debug, Clone)]\npub struct {name} {{}}\n"),
                force,
                opts,
            );
            if migration {
                let ts = chrono_like_timestamp();
                let mig_path = format!("database/migrations/{ts}_create_{snake}s_table.sql");
                let mig_sql = format!(
                    "-- Migration: create {snake}s table\nCREATE TABLE IF NOT EXISTS {snake}s (\n    id INTEGER PRIMARY KEY AUTOINCREMENT,\n    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP\n);\n"
                );
                code |= write_stub(&mig_path, &mig_sql, force, opts);
            }
            code
        }
        Commands::MakeController {
            name,
            resource,
            force,
        } => {
            let path = format!("core/src/controllers/{}.rs", to_snake(&name));
            let extra = if resource {
                " // resource controller\n"
            } else {
                "\n"
            };
            write_stub(
                &path,
                &format!("// Controller: {name}{extra}pub struct {name}Controller {{}}\n"),
                force,
                opts,
            )
        }
        Commands::MakeView { name, force } => {
            let path = format!("resources/views/{name}.fast");
            write_stub(
                &path,
                &format!("{{-- {name} view --}}\n<Page>\n  <Heading>{name}</Heading>\n</Page>\n"),
                force,
                opts,
            )
        }
        Commands::MakeComponent { name, force } => {
            let path = format!("resources/views/components/{}.fast", to_snake(&name));
            write_stub(&path, &format!("<{name} />\n"), force, opts)
        }
        Commands::MakeMigration { name, force } => {
            let ts = chrono_like_timestamp();
            let path = format!("database/migrations/{}_{}.sql", ts, to_snake(&name));
            write_stub(&path, &format!("-- Migration: {name}\n"), force, opts)
        }
        Commands::MakeMiddleware { name, force } => {
            let path = format!("core/src/middleware/{}.rs", to_snake(&name));
            write_stub(
                &path,
                &format!("// Middleware: {name}\npub struct {name} {{}}\n"),
                force,
                opts,
            )
        }
        Commands::MakeSeeder { name, force } => {
            let path = format!("database/seeders/{}.sql", to_snake(&name));
            write_stub(&path, &format!("-- Seeder: {name}\n"), force, opts)
        }
        Commands::MakeRequest { name, force } => {
            let path = format!("core/src/requests/{}.rs", to_snake(&name));
            write_stub(
                &path,
                &format!(
                    "// Request: {name}\n#[derive(Debug, serde::Deserialize, validator::Validate)]\npub struct {name}Request {{}}\n"
                ),
                force,
                opts,
            )
        }
        Commands::Migrate => with_runtime(|rt| rt.block_on(run_migrations(opts))),
        Commands::MigrateFresh { seed, force } => {
            if !force
                && !is_ci()
                && !confirm("This will drop all data and re-run migrations. Continue?")
            {
                opts.log("Aborted.");
                return 0;
            }
            with_runtime(|rt| {
                if let Some(file) = sqlite_file(&database_url()) {
                    let _ = fs::remove_file(&file);
                    opts.log(&format!("Removed {file}"));
                }
                let mut code = rt.block_on(run_migrations(opts));
                if seed && code == 0 {
                    code = rt.block_on(run_seeders(opts));
                }
                code
            })
        }
        Commands::RouteList => {
            init_core();
            let list = rufast::list();
            if opts.json {
                println!(
                    "{}",
                    serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string())
                );
            } else {
                for a in list {
                    opts.log(&format!("{:<20} http={:?} ipc={:?}", a.name, a.http, a.ipc));
                }
            }
            0
        }
        Commands::KeyGenerate => {
            let key = uuid::Uuid::new_v4().to_string().replace('-', "")
                + &uuid::Uuid::new_v4().to_string().replace('-', "");
            let path = ".env";
            let content = format!("APP_KEY={key}\n");
            let write_res = if Path::new(path).exists() {
                let existing = fs::read_to_string(path).unwrap_or_default();
                if existing.contains("APP_KEY=") {
                    opts.log("APP_KEY already present in .env");
                    return 0;
                }
                fs::write(path, existing + &content)
            } else {
                fs::write(path, content)
            };
            match write_res {
                Ok(()) => {
                    if opts.json {
                        println!("{}", serde_json::json!({ "generated": true }));
                    } else {
                        opts.log("Generated APP_KEY");
                    }
                    0
                }
                Err(e) => {
                    eprintln!("failed to write .env: {e}");
                    1
                }
            }
        }
        Commands::DbSeed => with_runtime(|rt| rt.block_on(run_seeders(opts))),
        Commands::Compile { target } => handle_compile(target, opts),
        Commands::DevWeb => with_runtime(|rt| rt.block_on(run_web_server(opts, None, None))),
        Commands::Serve { host, port } => {
            with_runtime(|rt| rt.block_on(run_web_server(opts, host, port)))
        }
        Commands::DevDesktop => {
            opts.log("Starting dev:desktop (checking tauri CLI)...");
            if tool_version("cargo").is_some() {
                if run_status("cargo", &["check", "-p", "rufast-desktop"]) {
                    0
                } else {
                    1
                }
            } else {
                eprintln!("cargo missing; cannot start dev:desktop");
                1
            }
        }
        Commands::DevMobile => {
            opts.log("Starting dev:mobile...");
            if tool_version("flutter").is_some() {
                if run_status("flutter", &["pub", "get"]) {
                    0
                } else {
                    1
                }
            } else {
                eprintln!("flutter SDK missing; install Flutter first");
                1
            }
        }
        Commands::BuildWeb { embed } => {
            opts.log(&format!("Building web (embed: {embed})..."));
            if run_status("cargo", &["build", "--release", "-p", "rufast-server"]) {
                0
            } else {
                1
            }
        }
        Commands::BuildDesktop => {
            opts.log("Building desktop...");
            if run_status("cargo", &["build", "--release", "-p", "rufast-desktop"]) {
                0
            } else {
                1
            }
        }
        Commands::BuildMobile { apk, aab, ipa } => {
            opts.log(&format!(
                "Building mobile (apk={apk} aab={aab} ipa={ipa})..."
            ));
            if tool_version("flutter").is_none() {
                eprintln!("flutter SDK missing; cannot build mobile target");
                return 1;
            }
            let arg = if aab {
                "appbundle"
            } else if ipa {
                "ipa"
            } else {
                "apk"
            };
            if run_status("flutter", &["build", arg]) {
                0
            } else {
                1
            }
        }
        Commands::Build { all } => {
            opts.log(&format!("Building workspace (all={all})..."));
            if run_status("cargo", &["build", "--workspace", "--release"]) {
                0
            } else {
                1
            }
        }
        Commands::Update { check, cli } => {
            if check {
                opts.log("Checking for Rufast updates...");
                if run_status("cargo", &["search", "rufast"]) {
                    0
                } else {
                    1
                }
            } else if cli || !std::path::Path::new("Cargo.toml").exists() {
                opts.log("Updating the Rufast CLI itself (use --force semantics)...");
                if run_status("cargo", &["install", "rufast", "--force"]) {
                    0
                } else {
                    1
                }
            } else {
                opts.log("Updating Rufast dependency in this project (no project files will be overwritten)...");
                if run_status("cargo", &["update", "-p", "rufast"]) {
                    opts.log("Rufast dependency updated. Run `cargo build` to verify.");
                    0
                } else {
                    if run_status("cargo", &["update"]) {
                        opts.log("Dependencies updated. Run `cargo build` to verify.");
                        0
                    } else {
                        1
                    }
                }
            }
        }
    }
}

fn with_runtime<F: FnOnce(&tokio::runtime::Runtime) -> i32>(f: F) -> i32 {
    match tokio::runtime::Runtime::new() {
        Ok(rt) => f(&rt),
        Err(e) => {
            eprintln!("cannot start async runtime: {e}");
            1
        }
    }
}

async fn run_web_server(opts: Opts, host: Option<String>, port: Option<u16>) -> i32 {
    let cfg = AppConfig::from_env();
    ensure_sqlite_parent(&cfg.database_url);
    let db = match rufast::Db::connect(&cfg.database_url).await {
        Ok(db) => db,
        Err(e) => {
            eprintln!("database connect failed: {e}");
            return 1;
        }
    };
    let addr = match (host, port) {
        (Some(h), Some(p)) => format!("{h}:{p}"),
        (Some(h), None) => format!("{h}:{}", cfg.port),
        (None, Some(p)) => format!("{}:{}", cfg.host, p),
        (None, None) => cfg.bind_addr(),
    };
    let ctx = Ctx::new(db, Arc::new(cfg), "boot".to_string());
    opts.log(&format!("Rufast server listening on http://{addr}"));
    if let Err(e) = rufast::serve(&addr, ctx).await {
        eprintln!("server error: {e}");
        return 1;
    }
    0
}

fn handle_libs_install(opts: Opts) -> i32 {
    opts.log("Installing libs (rust/js/dart)...");
    for dir in ["libs/crates", "libs/js", "libs/dart"] {
        if let Err(e) = fs::create_dir_all(dir) {
            eprintln!("cannot create {dir}: {e}");
            return 1;
        }
    }
    let cargo_ok = if tool_version("cargo").is_some() {
        opts.log("-> cargo vendor libs/crates");
        run_status("cargo", &["vendor", "libs/crates"])
    } else {
        opts.log("cargo missing; skipped rust vendoring");
        false
    };
    let pnpm_ok = if tool_version("pnpm").is_some() {
        opts.log("-> pnpm install --store-dir libs/js");
        run_status("pnpm", &["install", "--store-dir", "libs/js"])
    } else {
        opts.log("pnpm missing; skipped js install");
        false
    };
    let flutter_ok = tool_version("flutter").is_some();
    opts.log("Dart: run `flutter pub get` with PUB_CACHE=libs/dart");

    let lock = serde_json::json!({
        "rufast_version": env!("CARGO_PKG_VERSION"),
        "rust_vendored": cargo_ok,
        "js_store_installed": pnpm_ok,
        "flutter_available": flutter_ok,
    });
    if let Err(e) = fs::write(
        "libs/rufast.lock",
        serde_json::to_string_pretty(&lock).unwrap_or_default() + "\n",
    ) {
        eprintln!("cannot write libs/rufast.lock: {e}");
        return 1;
    }
    opts.log("Wrote libs/rufast.lock");
    0
}

fn handle_doctor(opts: Opts) -> i32 {
    let checks = [
        ("rustc", "Install Rust via https://rustup.rs"),
        ("cargo", "Install Rust toolchain via https://rustup.rs"),
        ("node", "Install Node.js LTS from https://nodejs.org"),
        (
            "pnpm",
            "Install pnpm: corepack enable && corepack prepare pnpm@latest --activate",
        ),
        (
            "flutter",
            "Install Flutter SDK from https://docs.flutter.dev/get-started/install",
        ),
    ];
    let mut results = Vec::new();
    for (tool, fix) in checks {
        let ver = tool_version(tool);
        let ok = ver.is_some();
        results.push(serde_json::json!({
            "tool": tool,
            "ok": ok,
            "version": ver,
            "fix": if ok { None } else { Some(fix) },
        }));
    }

    if opts.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&results).unwrap_or_else(|_| "[]".to_string())
        );
    } else {
        for item in &results {
            let tool = item["tool"].as_str().unwrap_or("");
            if item["ok"].as_bool().unwrap_or(false) {
                let ver = item["version"].as_str().unwrap_or("ok");
                opts.log(&format!("{tool:<8} ok ({ver})"));
            } else {
                let fix = item["fix"].as_str().unwrap_or("");
                opts.log(&format!("{tool:<8} missing -> {fix}"));
            }
        }
    }
    0
}

fn handle_compile(target: Option<String>, opts: Opts) -> i32 {
    let spec = target.unwrap_or_else(|| "all".into());
    let targets: Vec<rufast::Target> = if spec == "all" {
        vec![
            rufast::Target::Web,
            rufast::Target::Desktop,
            rufast::Target::Mobile,
        ]
    } else {
        match spec.parse() {
            Ok(t) => vec![t],
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        }
    };

    let views_root = Path::new("resources/views");
    let fast_files = collect_fast_files(views_root);
    if fast_files.is_empty() {
        eprintln!("no .fast templates found in {}", views_root.display());
        return 1;
    }

    let out_dir = Path::new("storage/compiled");
    if let Err(e) = fs::create_dir_all(out_dir) {
        eprintln!("cannot create {}: {e}", out_dir.display());
        return 1;
    }

    let mut compiled_paths = Vec::new();
    let mut had_error = false;

    for src_path in &fast_files {
        let source = match fs::read_to_string(src_path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("cannot read {}: {e}", src_path.display());
                had_error = true;
                continue;
            }
        };
        let rel = src_path.strip_prefix(views_root).unwrap_or(src_path);
        for &t in &targets {
            match rufast::compile(&source, t) {
                Ok(output) => {
                    let ext = match t {
                        rufast::Target::Web | rufast::Target::Desktop => "html",
                        rufast::Target::Mobile => "dart",
                    };
                    let mut out_path = out_dir.join(t.as_str()).join(rel);
                    out_path.set_extension(ext);
                    if let Some(parent) = out_path.parent()
                        && let Err(e) = fs::create_dir_all(parent)
                    {
                        eprintln!("cannot create {}: {e}", parent.display());
                        had_error = true;
                        continue;
                    }
                    if let Err(e) = fs::write(&out_path, &output) {
                        eprintln!("cannot write {}: {e}", out_path.display());
                        had_error = true;
                    } else {
                        let p = out_path.display().to_string();
                        opts.log(&format!("compiled {} -> {p}", t.as_str()));
                        compiled_paths.push(p);
                    }
                }
                Err(e) => {
                    eprintln!(
                        "compile error ({}, {}): {e:?}",
                        src_path.display(),
                        t.as_str()
                    );
                    had_error = true;
                }
            }
        }
    }

    // Also emit RufastUI design-token assets (CSS + Dart ThemeExtension).
    let tokens = Tokens::from_file("resources/design-tokens.json")
        .unwrap_or_else(|_| Tokens::default_builtin());
    let css_path = out_dir.join("rufast-ui.css");
    let dart_path = out_dir.join("rufast_theme.dart");
    if fs::write(&css_path, tokens.to_css_stylesheet()).is_ok() {
        compiled_paths.push(css_path.display().to_string());
    }
    if fs::write(&dart_path, tokens.to_dart_theme_extension()).is_ok() {
        compiled_paths.push(dart_path.display().to_string());
    }

    if opts.json {
        println!(
            "{}",
            serde_json::json!({
                "ok": !had_error,
                "outputs": compiled_paths,
            })
        );
    }
    i32::from(had_error)
}

fn collect_fast_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            out.extend(collect_fast_files(&p));
        } else if p.extension().is_some_and(|x| x == "fast") {
            out.push(p);
        }
    }
    out
}

fn scaffold_project(name: &str, db: &str, targets: &[String], ui: &str) -> Result<(), String> {
    let project_name = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(name)
        .to_string();
    let root = Path::new(name);
    if root.exists() {
        return Err(format!("directory '{name}' already exists"));
    }
    fs::create_dir_all(root).map_err(|e| format!("cannot create {name}: {e}"))?;
    let name = project_name;

    let tokens_json = r##"{
  "tints": {
    "aurora": {
      "light": { "bg": "#faf5ff", "surface": "#f3e8ff", "text": "#3b0764", "border": "#d8b4fe" },
      "dark": { "bg": "#1e1b4b", "surface": "#312e81", "text": "#e9d5ff", "border": "#4c1d95" }
    }
  },
  "radius": { "clay": 24, "glass": 20 },
  "blur": { "glass": 22 },
  "saturate": { "glass": 180 },
  "motion": { "duration_ms": 200, "easing": "cubic-bezier(.4,0,.2,1)" }
}
"##;

    let mut files: Vec<(&str, String)> = vec![
        (
            "rufast.toml",
            {
                let web = targets.iter().any(|t| t == "web");
                let desktop = targets.iter().any(|t| t == "desktop");
                let mobile = targets.iter().any(|t| t == "mobile");
                format!(
                    "[project]\nname = \"{name}\"\nversion = \"0.1.0\"\n\n[targets]\nweb = {web}\ndesktop = {desktop}\nmobile = {mobile}\n\n[database]\ndefault = \"{db}\"\n\n[ui]\nengine = \"{ui}\"\n",
                )
            },
        ),
        (
            ".env.example",
            "APP_KEY=change-me-generate-with-rufast-key-generate\nAPP_ENV=development\nDATABASE_URL=sqlite://storage/app.db?mode=rwc\nHOST=127.0.0.1\nPORT=3000\n".to_string(),
        ),
        (
            ".gitignore",
            "target/\n.env\nstorage/*.db\nstorage/compiled/\nAGENTS.md\n".to_string(),
        ),
        (
            "README.md",
            format!(
                "# {name}\n\nGenerated by [Rufast](https://github.com/kangpcode/rufast).\n\n## Targets\n\nConfigured in `rufast.toml`.\n\n## Quick start\n\n```bash\nrufast dev:web\nrufast compile --target all\nrufast migrate\n```\n\n## Structure\n\n- `resources/views` — `.fast` templates\n- `resources/design-tokens.json` — design tokens\n- `database/migrations` — SQL migrations\n- `database/seeders` — SQL seeders\n- `storage/` — runtime data\n\n## Commands\n\n- `rufast new` scaffold\n- `rufast make:model`, `make:controller`, `make:view`, `make:component`\n- `rufast route:list`, `rufast migrate`, `rufast db:seed`\n- `rufast build --all`\n"
            ),
        ),
        ("resources/design-tokens.json", tokens_json.to_string()),
        (
            "database/migrations/0001_create_users_table.sql",
            "-- Migration: create users table\nCREATE TABLE IF NOT EXISTS users (\n    id INTEGER PRIMARY KEY AUTOINCREMENT,\n    email TEXT NOT NULL UNIQUE,\n    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP\n);\n".to_string(),
        ),
        (
            "database/seeders/users.sql",
            "-- Seeder: users\nINSERT INTO users (email) VALUES ('admin@example.com');\n".to_string(),
        ),
        ("database/migrations/.gitkeep", String::new()),
        ("database/seeders/.gitkeep", String::new()),
        ("storage/logs/.gitkeep", String::new()),
        (
            "Cargo.toml",
            format!(
                "[workspace]\nresolver = \"2\"\nmembers = [\"core\"]\n\n[workspace.package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"MIT OR Apache-2.0\"\n"
            ),
        ),
        (
            "core/Cargo.toml",
            format!(
                "[package]\nname = \"{name}-core\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nrufast = \"0.4\"\n"
            ),
        ),
        (
            ".github/workflows/ci.yml",
            "name: CI\non: [push, pull_request]\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - uses: dtolnay/rust-toolchain@stable\n      - run: cargo fmt --check\n      - run: cargo clippy --workspace --all-targets -- -D warnings\n      - run: cargo test --workspace\n".to_string(),
        ),
        ("core/src/lib.rs", format!("// Rufast core for {name}\n")),
    ];

    if targets.iter().any(|t| t == "desktop") {
        files.push((
            "desktop/README.md",
            format!("# {name} Desktop (Tauri)\n\nRun with `rufast dev:desktop`.\n"),
        ));
        files.push(("desktop/.gitkeep", String::new()));
    }
    if targets.iter().any(|t| t == "mobile") {
        files.push((
            "mobile/README.md",
            format!("# {name} Mobile (Flutter)\n\nRun with `rufast dev:mobile`.\n"),
        ));
        files.push(("mobile/.gitkeep", String::new()));
    }
    if targets.iter().any(|t| t == "web") {
        files.push((
            "resources/views/layouts/app.fast",
            "{{-- base layout --}}\n<Page surface=\"liquid\" tint=\"aurora\">\n  <LiquidNavbar title=\"{name}\" />\n  <Column gap=\"lg\" padding=\"lg\">\n    @yield('content')\n  </Column>\n</Page>\n".replace("{name}", &name),
        ));
    }

    if ui == "wfast" {
        files.push((
            "resources/views/welcome.wfast",
            format!(
                "// Rufast WFAST view (pure Rust UI)\n// Implement target-specific rendering here.\npub fn render_web() -> String {{\n    format!(\"<main><h1>Welcome to {name}</h1></main>\")\n}}\n\npub fn render_desktop() -> String {{\n    format!(\"Welcome to {name}\")\n}}\n\npub fn render_mobile() -> String {{\n    format!(\"Welcome to {name}\")\n}}\n",
                name = name
            ),
        ));
    } else {
        files.push((
            "resources/views/welcome.fast",
            "{{-- welcome --}}\n<Page surface=\"liquid\" tint=\"aurora\">\n  <LiquidNavbar title=\"{name}\" />\n  <Column gap=\"lg\">\n    <Heading level=\"1\">Welcome to {name}</Heading>\n    <Text>A Rufast app for web, desktop, and mobile from one `.fast` source.</Text>\n    <Row gap=\"md\">\n      <ClayButton action=\"health.ping\" tint=\"aurora\">Ping health</ClayButton>\n      <ClayButton action=\"users.store\" tint=\"ocean\">Create user</ClayButton>\n    </Row>\n  </Column>\n</Page>\n"
                .replace("{name}", &name),
        ));
    }

    for (rel, content) in &files {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
        }
        fs::write(&path, content).map_err(|e| format!("write {}: {e}", path.display()))?;
    }
    Ok(())
}

/// Run every `*.sql` migration in `database/migrations` (sorted by name).
/// Returns 0 on success, 1 if any migration failed.
async fn run_migrations(opts: Opts) -> i32 {
    let url = database_url();
    ensure_sqlite_parent(&url);
    let db = match rufast::connect_from_env().await {
        Ok(db) => db,
        Err(e) => {
            eprintln!("database connect failed: {e}");
            return 1;
        }
    };

    let dir = Path::new("database/migrations");
    let mut files: Vec<_> = match fs::read_dir(dir) {
        Ok(rd) => rd
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "sql"))
            .collect(),
        Err(_) => Vec::new(),
    };
    files.sort();

    if files.is_empty() {
        opts.log(&format!("No migrations found in {}.", dir.display()));
        return 0;
    }

    let mut failed = 0;
    for file in files {
        let sql = match fs::read_to_string(&file) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("cannot read {}: {e}", file.display());
                failed += 1;
                continue;
            }
        };
        if sql.trim().is_empty() {
            continue;
        }
        match db.execute(&sql).await {
            Ok(()) => opts.log(&format!("Migrated {}", file.display())),
            Err(e) => {
                eprintln!("Migration {} failed: {e}", file.display());
                failed += 1;
            }
        }
    }

    i32::from(failed > 0)
}

/// Run every `*.sql` seeder in `database/seeders` (sorted by name).
async fn run_seeders(opts: Opts) -> i32 {
    let url = database_url();
    ensure_sqlite_parent(&url);
    let db = match rufast::connect_from_env().await {
        Ok(db) => db,
        Err(e) => {
            eprintln!("database connect failed: {e}");
            return 1;
        }
    };

    let dir = Path::new("database/seeders");
    let mut files: Vec<_> = match fs::read_dir(dir) {
        Ok(rd) => rd
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "sql"))
            .collect(),
        Err(_) => Vec::new(),
    };
    files.sort();

    if files.is_empty() {
        opts.log(&format!("No seeders found in {}.", dir.display()));
        return 0;
    }

    let mut failed = 0;
    for file in files {
        let sql = match fs::read_to_string(&file) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("cannot read {}: {e}", file.display());
                failed += 1;
                continue;
            }
        };
        if sql.trim().is_empty() {
            continue;
        }
        match db.execute(&sql).await {
            Ok(()) => opts.log(&format!("Seeded {}", file.display())),
            Err(e) => {
                eprintln!("Seeder {} failed: {e}", file.display());
                failed += 1;
            }
        }
    }

    i32::from(failed > 0)
}

/// Read `DATABASE_URL` (or the sqlite default).
fn database_url() -> String {
    std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://storage/rufast.db?mode=rwc".to_string())
}

/// Extract the file path from a `sqlite://` URL, if it is one.
fn sqlite_file(url: &str) -> Option<String> {
    let rest = url.strip_prefix("sqlite://")?;
    let path = rest.split('?').next().unwrap_or(rest);
    if path.is_empty() || path == ":memory:" {
        return None;
    }
    Some(path.to_string())
}

/// Create the parent directory of a sqlite file so connecting can succeed.
fn ensure_sqlite_parent(url: &str) {
    if let Some(file) = sqlite_file(url)
        && let Some(parent) = Path::new(&file).parent()
    {
        let _ = fs::create_dir_all(parent);
    }
}

fn is_ci() -> bool {
    std::env::var("CI").is_ok_and(|v| v == "true" || v == "1")
}

fn confirm(prompt: &str) -> bool {
    use std::io::Write;
    print!("{prompt} [y/N] ");
    let _ = std::io::stdout().flush();
    let mut s = String::new();
    if std::io::stdin().read_line(&mut s).is_err() {
        return false;
    }
    matches!(s.trim().to_lowercase().as_str(), "y" | "yes")
}

fn write_stub(path: &str, content: &str, force: bool, opts: Opts) -> i32 {
    if let Some(parent) = Path::new(path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    if Path::new(path).exists() && !force {
        opts.log(&format!("File exists, skipping (use --force): {path}"));
        return 0;
    }
    match fs::write(path, content) {
        Ok(_) => {
            opts.log(&format!("Created {path}"));
            0
        }
        Err(e) => {
            eprintln!("Failed to create {path}: {e}");
            1
        }
    }
}

/// Parse a comma-separated target spec into a normalized list of targets.
/// Accepted: all, web, desktop, mobile (and comma combinations).
fn parse_targets(spec: &str) -> Result<Vec<String>, String> {
    let spec = spec.trim().to_lowercase();
    if spec == "all" || spec.is_empty() {
        return Ok(vec!["web".into(), "desktop".into(), "mobile".into()]);
    }
    let mut out = Vec::new();
    for part in spec.split(',') {
        let p = part.trim();
        match p {
            "web" | "desktop" | "mobile" => {
                if !out.iter().any(|x| x == p) {
                    out.push(p.to_string());
                }
            }
            "all" => {
                for t in ["web", "desktop", "mobile"] {
                    if !out.iter().any(|x| x == t) {
                        out.push(t.to_string());
                    }
                }
            }
            other => {
                return Err(format!(
                    "unknown target '{other}'; use web, desktop, mobile, all, or comma combinations"
                ));
            }
        }
    }
    if out.is_empty() {
        Ok(vec!["web".into(), "desktop".into(), "mobile".into()])
    } else {
        Ok(out)
    }
}

fn to_snake(s: &str) -> String {
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_lowercase().next().unwrap_or(c));
    }
    out
}

fn tool_version(tool: &str) -> Option<String> {
    let out = std::process::Command::new(tool)
        .arg("--version")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().next().unwrap_or("").trim();
    if line.is_empty() {
        Some("ok".to_string())
    } else {
        Some(line.to_string())
    }
}

/// Run a command, returning whether it exited successfully.
fn run_status(program: &str, args: &[&str]) -> bool {
    match std::process::Command::new(program).args(args).status() {
        Ok(s) => s.success(),
        Err(e) => {
            eprintln!("cannot run {program}: {e}");
            false
        }
    }
}

fn chrono_like_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_creates_expected_files() {
        let dir = std::env::temp_dir().join(format!("rufast-new-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let name = dir.to_str().unwrap().to_string();

        scaffold_project(
            &name,
            "sqlite",
            &[
                "web".to_string(),
                "desktop".to_string(),
                "mobile".to_string(),
            ],
            "fast",
        )
        .expect("scaffold");

        assert!(dir.join("rufast.toml").exists());
        assert!(dir.join("resources/views/welcome.fast").exists());
        assert!(dir.join("resources/design-tokens.json").exists());
        assert!(dir.join("database/migrations/.gitkeep").exists());

        let welcome = fs::read_to_string(dir.join("resources/views/welcome.fast")).unwrap();
        assert!(welcome.contains("Welcome to"));
        assert!(welcome.contains("<Page"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scaffold_refuses_existing_dir() {
        let dir = std::env::temp_dir().join(format!("rufast-new-exists-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let name = dir.to_str().unwrap().to_string();
        assert!(scaffold_project(&name, "sqlite", &["web".to_string()], "fast").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn snake_case_conversion() {
        assert_eq!(to_snake("UserProfile"), "user_profile");
        assert_eq!(to_snake("Order"), "order");
    }

    #[test]
    fn parses_targets() {
        assert_eq!(
            parse_targets("all").unwrap(),
            vec!["web", "desktop", "mobile"]
        );
        assert_eq!(
            parse_targets("web,desktop").unwrap(),
            vec!["web", "desktop"]
        );
        assert!(parse_targets("foo").is_err());
    }

    #[test]
    fn scaffold_honours_target_selection() {
        let dir = std::env::temp_dir().join(format!("rufast-target-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let name = dir.to_str().unwrap().to_string();
        scaffold_project(&name, "sqlite", &["web".to_string()], "fast").expect("scaffold");
        assert!(dir.join("resources/views/welcome.fast").exists());
        assert!(!dir.join("desktop/README.md").exists());
        assert!(!dir.join("mobile/README.md").exists());
        let toml = fs::read_to_string(dir.join("rufast.toml")).unwrap();
        assert!(toml.contains("web = true"));
        assert!(toml.contains("desktop = false"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_sqlite_file() {
        assert_eq!(
            sqlite_file("sqlite://storage/app.db?mode=rwc"),
            Some("storage/app.db".to_string())
        );
        assert_eq!(sqlite_file("sqlite::memory:"), None);
        assert_eq!(sqlite_file("postgres://localhost/db"), None);
    }
}
