use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "rufast", version, about = "Rufast Framework by kangpcode")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(clap::Subcommand, Debug)]
enum Commands {
    About,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Some(Commands::About) => println!("Rufast Framework by kangpcode"),
        None => println!("Rufast Framework by kangpcode"),
    }
}
