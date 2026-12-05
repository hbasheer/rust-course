fn main() {
    // Cargo passes package metadata to the compiler as environment variables.
    println!("package: {}", env!("CARGO_PKG_NAME"));
    println!("version: {}", env!("CARGO_PKG_VERSION"));
    println!("binary: {}", env!("CARGO_BIN_NAME"));

    if cfg!(debug_assertions) {
        println!("built in debug mode");
    } else {
        println!("built in release mode");
    }

    let level = option_env!("APP_LOG").unwrap_or("info"); // set at compile time, if at all
    println!("log level: {level}");
}
