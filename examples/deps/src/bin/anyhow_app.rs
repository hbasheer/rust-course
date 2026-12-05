use anyhow::{Context, Result, anyhow, bail, ensure};

fn parse_port(raw: &str) -> Result<u16> {
    let port: u16 = raw.trim().parse().with_context(|| format!("port {raw:?} is not a number"))?; // adds context to the error
    ensure!(port >= 1024, "port {port} is reserved, pick 1024 or above");
    Ok(port)
}

fn load(path: &str) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("reading config file {path}"))
}

fn pick(env: Option<&str>) -> Result<&str> {
    match env {
        Some("dev") | Some("prod") => Ok(env.unwrap()),
        Some(other) => bail!("unknown environment {other}"), // return early with an error
        None => Err(anyhow!("APP_ENV is not set")),
    }
}

fn main() {
    for raw in ["8080", "80", "http"] {
        match parse_port(raw) {
            Ok(p) => println!("ok: {p}"),
            Err(e) => println!("error: {e:#}"), // {:#} prints the whole chain on one line
        }
    }
    if let Err(e) = load("/missing/app.toml") {
        println!("error: {e}");
        for cause in e.chain().skip(1) {
            println!("  caused by: {cause}");
        }
    }
    println!("{:?} / {}", pick(Some("dev")).ok(), pick(Some("staging")).unwrap_err());
}
