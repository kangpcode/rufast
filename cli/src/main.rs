use clap::{Parser, Subcommand};
use rufast_core::init as init_core;
use std::fs;
use std::path::Path;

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

#[derive(Subcommand, Debug)]
enum Commands {
    New {
        name: String,
        #[arg(long)]
        db: Option<String>,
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
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        None => println!("Rufast Framework by kangpcode"),
        Some(cmd) => handle(cmd, cli.json),
    }
}

fn handle(cmd: Commands, json: bool) {
    match cmd {
        Commands::About => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "name": "rufast",
                        "version": env!("CARGO_PKG_VERSION"),
                        "author": "kangpcode",
                    })
                );
            } else {
                println!("Rufast Framework by kangpcode");
            }
        }
        Commands::New { name, db } => {
            let db = db.unwrap_or_else(|| "sqlite".into());
            match scaffold_project(&name, &db) {
                Ok(()) => println!("Created project '{name}' (db: {db})"),
                Err(e) => eprintln!("{e}"),
            }
        }
        Commands::LibsInstall => {
            println!("Installing libs (rust/js/dart)...");
            for dir in ["libs/crates", "libs/js", "libs/dart"] {
                if let Err(e) = fs::create_dir_all(dir) {
                    eprintln!("cannot create {dir}: {e}");
                }
            }
            if which("cargo") {
                println!("-> cargo vendor libs/crates");
                run_status("cargo", &["vendor", "libs/crates"]);
            } else {
                println!("cargo missing; skipped rust vendoring");
            }
            if which("pnpm") {
                println!("-> pnpm install --store-dir libs/js");
                run_status("pnpm", &["install", "--store-dir", "libs/js"]);
            } else {
                println!("pnpm missing; skipped js install");
            }
            println!("Dart: run `flutter pub get` with PUB_CACHE=libs/dart");
        }
        Commands::LibsAdd { pkg } => {
            if which("cargo") {
                println!("-> cargo add {pkg}");
                run_status("cargo", &["add", &pkg]);
            } else {
                eprintln!("cargo missing; cannot add {pkg}");
            }
        }
        Commands::LibsClean { force } => {
            if !force
                && !is_ci()
                && !confirm("Remove libs/crates, libs/js and libs/dart?")
            {
                println!("Aborted.");
                return;
            }
            for dir in ["libs/crates", "libs/js", "libs/dart"] {
                match fs::remove_dir_all(dir) {
                    Ok(()) => println!("Removed {dir}"),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => eprintln!("cannot remove {dir}: {e}"),
                }
            }
        }
        Commands::Doctor => {
            for tool in ["cargo", "node", "pnpm", "flutter"] {
                let ok = which(tool);
                println!("{:<8} {}", tool, if ok { "ok" } else { "missing" });
            }
        }
        Commands::MakeModel {
            name,
            migration,
            force,
        } => {
            let path = format!("core/src/models/{}.rs", to_snake(&name));
            write_stub(
                &path,
                &format!("// Model: {}\npub struct {} {{}}\n", name, name),
                force,
            );
            if migration {
                println!("  (migration requested)");
            }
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
                &format!(
                    "// Controller: {}{}\npub struct {}Controller {{}}\n",
                    name, extra, name
                ),
                force,
            );
        }
        Commands::MakeView { name, force } => {
            let path = format!("resources/views/{}.fast", name);
            write_stub(
                &path,
                &format!(
                    "{{-- {} view --}}\n<Page>\n  <Heading>{}</Heading>\n</Page>\n",
                    name, name
                ),
                force,
            );
        }
        Commands::MakeComponent { name, force } => {
            let path = format!("resources/views/components/{}.fast", to_snake(&name));
            write_stub(&path, &format!("<{} />\n", name), force);
        }
        Commands::MakeMigration { name, force } => {
            let ts = chrono_like_timestamp();
            let path = format!("database/migrations/{}_{}.sql", ts, to_snake(&name));
            write_stub(&path, &format!("-- Migration: {}\n", name), force);
        }
        Commands::MakeMiddleware { name, force } => {
            let path = format!("core/src/middleware/{}.rs", to_snake(&name));
            write_stub(
                &path,
                &format!("// Middleware: {}\npub struct {} {{}}\n", name, name),
                force,
            );
        }
        Commands::MakeSeeder { name, force } => {
            let path = format!("database/seeders/{}.rs", to_snake(&name));
            write_stub(&path, &format!("// Seeder: {}\n", name), force);
        }
        Commands::MakeRequest { name, force } => {
            let path = format!("core/src/requests/{}.rs", to_snake(&name));
            write_stub(&path, &format!("// Request: {}\n", name), force);
        }
        Commands::Migrate => {
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("cannot start async runtime: {e}");
                    return;
                }
            };
            if rt.block_on(run_migrations()) != 0 {
                std::process::exit(1);
            }
        }
        Commands::MigrateFresh { seed, force } => {
            if !force
                && !is_ci()
                && !confirm("This will drop all data and re-run migrations. Continue?")
            {
                println!("Aborted.");
                return;
            }
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("cannot start async runtime: {e}");
                    return;
                }
            };
            if let Some(file) = sqlite_file(&database_url()) {
                let _ = fs::remove_file(&file);
                println!("Removed {file}");
            }
            let mut code = rt.block_on(run_migrations());
            if seed && code == 0 {
                code = rt.block_on(run_seeders());
            }
            if code != 0 {
                std::process::exit(1);
            }
        }
        Commands::RouteList => {
            init_core();
            let list = rufast_core::list();
            if json {
                println!(
                    "{}",
                    serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string())
                );
            } else {
                for a in list {
                    println!("{:<20} http={:?} ipc={:?}", a.name, a.http, a.ipc);
                }
            }
        }
        Commands::KeyGenerate => {
            let key = uuid::Uuid::new_v4().to_string().replace('-', "")
                + &uuid::Uuid::new_v4().to_string().replace('-', "");
            let path = ".env";
            let content = format!("APP_KEY={}\n", key);
            if Path::new(path).exists() {
                let existing = fs::read_to_string(path).unwrap_or_default();
                if existing.contains("APP_KEY=") {
                    println!("APP_KEY already present in .env");
                    return;
                }
                fs::write(path, existing + &content).ok();
            } else {
                fs::write(path, content).ok();
            }
            println!("Generated APP_KEY");
        }
        Commands::DbSeed => {
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("cannot start async runtime: {e}");
                    return;
                }
            };
            if rt.block_on(run_seeders()) != 0 {
                std::process::exit(1);
            }
        }
        Commands::Compile { target } => {
            let spec = target.unwrap_or_else(|| "all".into());
            let targets: Vec<rufast_compiler::Target> = if spec == "all" {
                vec![
                    rufast_compiler::Target::Web,
                    rufast_compiler::Target::Desktop,
                    rufast_compiler::Target::Mobile,
                ]
            } else {
                match spec.parse() {
                    Ok(t) => vec![t],
                    Err(e) => {
                        eprintln!("{e}");
                        return;
                    }
                }
            };

            let src_path = "resources/views/demo.fast";
            let source = match fs::read_to_string(src_path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("cannot read {src_path}: {e}");
                    return;
                }
            };

            let out_dir = Path::new("storage/compiled");
            if let Err(e) = fs::create_dir_all(out_dir) {
                eprintln!("cannot create {}: {e}", out_dir.display());
                return;
            }

            for t in targets {
                match rufast_compiler::compile(&source, t) {
                    Ok(output) => {
                        let ext = match t {
                            rufast_compiler::Target::Web => "html",
                            rufast_compiler::Target::Desktop => "html",
                            rufast_compiler::Target::Mobile => "dart",
                        };
                        let path = out_dir.join(format!("demo.{ext}"));
                        if let Err(e) = fs::write(&path, &output) {
                            eprintln!("cannot write {}: {e}", path.display());
                        } else {
                            println!("compiled {} -> {}", t.as_str(), path.display());
                        }
                    }
                    Err(e) => eprintln!("compile error ({:?}): {e:?}", t),
                }
            }
        }
        Commands::DevWeb => println!("Starting dev:web..."),
        Commands::DevDesktop => println!("Starting dev:desktop..."),
        Commands::DevMobile => println!("Starting dev:mobile..."),
        Commands::BuildWeb { embed } => {
            println!("Building web (embed: {})...", embed);
            let status = std::process::Command::new("cargo")
                .args(["build", "--release", "-p", "rufast-server"])
                .status();
            println!("status: {:?}", status);
        }
        Commands::BuildDesktop => {
            println!("Building desktop...");
            let status = std::process::Command::new("cargo")
                .args(["build", "--release", "-p", "rufast-desktop"])
                .status();
            println!("status: {:?}", status);
        }
        Commands::BuildMobile { apk, aab, ipa } => {
            println!("Building mobile (apk={} aab={} ipa={})...", apk, aab, ipa);
        }
        Commands::Build { all } => {
            println!("Building all: {}...", all);
            let status = std::process::Command::new("cargo")
                .args(["build", "--workspace", "--release"])
                .status();
            println!("status: {:?}", status);
        }
    }
}

fn scaffold_project(name: &str, db: &str) -> Result<(), String> {
    let root = Path::new(name);
    if root.exists() {
        return Err(format!("directory '{name}' already exists"));
    }
    fs::create_dir_all(root).map_err(|e| format!("cannot create {name}: {e}"))?;

    let files: Vec<(&str, String)> = vec![
        (
            "rufast.toml",
            format!(
                "[project]\nname = \"{name}\"\nversion = \"0.1.0\"\n\n[database]\ndefault = \"{db}\"\n"
            ),
        ),
        (
            ".env.example",
            "APP_KEY=change-me-generate-with-rufast-key-generate\nAPP_ENV=development\nDATABASE_URL=sqlite://storage/app.db?mode=rwc\n".to_string(),
        ),
        (
            ".gitignore",
            "target/\n.env\nstorage/*.db\nstorage/compiled/\n".to_string(),
        ),
        ("README.md", format!("# {name}\n\nGenerated by Rufast.\n")),
        (
            "resources/views/welcome.fast",
            "{{-- welcome --}}\n<Page>\n  <Heading>Welcome to {name}</Heading>\n</Page>\n"
                .replace("{name}", name),
        ),
        ("database/migrations/.gitkeep", String::new()),
        ("core/src/lib.rs", format!("// Rufast core for {name}\n")),
    ];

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
async fn run_migrations() -> i32 {
    let url = database_url();
    ensure_sqlite_parent(&url);
    let db = match rufast_core::connect_from_env().await {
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
        println!("No migrations found in {}.", dir.display());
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
            Ok(()) => println!("Migrated {}", file.display()),
            Err(e) => {
                eprintln!("Migration {} failed: {e}", file.display());
                failed += 1;
            }
        }
    }

    if failed > 0 { 1 } else { 0 }
}

/// Run every `*.sql` seeder in `database/seeders` (sorted by name).
async fn run_seeders() -> i32 {
    let url = database_url();
    ensure_sqlite_parent(&url);
    let db = match rufast_core::connect_from_env().await {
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
        println!("No seeders found in {}.", dir.display());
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
            Ok(()) => println!("Seeded {}", file.display()),
            Err(e) => {
                eprintln!("Seeder {} failed: {e}", file.display());
                failed += 1;
            }
        }
    }

    if failed > 0 { 1 } else { 0 }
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

fn write_stub(path: &str, content: &str, force: bool) {
    if let Some(parent) = Path::new(path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    if Path::new(path).exists() && !force {
        println!("File exists, skipping (use --force): {}", path);
        return;
    }
    match fs::write(path, content) {
        Ok(_) => println!("Created {}", path),
        Err(e) => eprintln!("Failed to create {}: {}", path, e),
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

fn which(tool: &str) -> bool {
    std::process::Command::new(tool)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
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

        scaffold_project(&name, "sqlite").expect("scaffold");

        assert!(dir.join("rufast.toml").exists());
        assert!(dir.join("resources/views/welcome.fast").exists());
        assert!(dir.join("database/migrations/.gitkeep").exists());

        let welcome = fs::read_to_string(dir.join("resources/views/welcome.fast")).unwrap();
        assert!(welcome.contains("Welcome to"));
        assert!(welcome.contains("<Page>"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scaffold_refuses_existing_dir() {
        let dir = std::env::temp_dir().join(format!("rufast-new-exists-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let name = dir.to_str().unwrap().to_string();
        assert!(scaffold_project(&name, "sqlite").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn snake_case_conversion() {
        assert_eq!(to_snake("UserProfile"), "user_profile");
        assert_eq!(to_snake("Order"), "order");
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
