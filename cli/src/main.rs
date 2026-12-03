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
    LibsClean,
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
        Commands::LibsInstall => println!("Installing libs (rust/js/dart)..."),
        Commands::LibsAdd { pkg } => println!("Adding package: {}", pkg),
        Commands::LibsClean => println!("Cleaning libs..."),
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
        Commands::MigrateFresh { seed } => {
            println!("Fresh migration (seed: {})...", seed);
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
        Commands::DbSeed => println!("Seeding database..."),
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

fn chrono_like_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_string())
}
