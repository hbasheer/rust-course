use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
struct Config {
    name: String,
    port: u16,
    #[serde(default)]
    debug: bool,
    database: Database,
    #[serde(default)]
    admins: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Database {
    url: String,
    max_connections: u32,
}

const FILE: &str = r#"
name = "shop"
port = 8080
admins = ["ana", "bo"]

[database]
url = "sqlite://shop.db"
max_connections = 5
"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfg: Config = toml::from_str(FILE)?;
    println!("{} on port {}, debug {}, db {} ({} connections)", cfg.name, cfg.port, cfg.debug, cfg.database.url, cfg.database.max_connections);
    println!("admins: {:?}", cfg.admins);

    let written = toml::to_string(&cfg)?;
    println!("--- serialized ---\n{written}");

    let err = toml::from_str::<Config>("name = 'x'\nport = 'eighty'").unwrap_err();
    println!("error: {}", err.message());

    let table: toml::Table = FILE.parse()?; // untyped access
    println!("untyped port: {}", table["port"]);
    Ok(())
}
