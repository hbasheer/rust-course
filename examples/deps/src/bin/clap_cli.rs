use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "shop", version = "1.2.0", about = "Manage a small shop")]
struct Cli {
    #[arg(short, long, global = true)] // -v / --verbose, allowed after any subcommand
    verbose: bool,
    #[arg(long, env = "SHOP_DB", default_value = "shop.db")]
    db: String,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Add a product
    Add {
        name: String, // positional argument
        #[arg(short, long, default_value_t = 1)]
        qty: u32,
    },
    /// List products
    List {
        #[arg(long, value_enum, default_value_t = Format::Table)]
        format: Format,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Format {
    Table,
    Json,
}

fn main() {
    for args in [
        vec!["shop", "add", "tea", "--qty", "3"],
        vec!["shop", "--db", "test.db", "list", "--format", "json", "-v"],
        vec!["shop", "add"],
    ] {
        match Cli::try_parse_from(&args) {
            // try_parse_from: parse a given list instead of the real command line
            Ok(cli) => println!("{cli:?}"),
            Err(e) => println!("{}", e.to_string().lines().next().unwrap_or("")), // the message starts with "error:"
        }
    }
}
