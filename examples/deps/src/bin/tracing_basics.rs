use tracing::{Level, debug, error, info, instrument, span, warn};

#[instrument(skip(password))] // a span recording the arguments, minus the secret
fn login(name: &str, password: &str) -> bool {
    debug!(len = password.len(), "checking password");
    let ok = password == "hunter2";
    if !ok {
        warn!("wrong password");
    }
    ok
}

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .without_time() // stable output for this page; keep timestamps in real apps
        .with_target(false)
        .with_ansi(false)
        .init();

    info!("server starting");
    info!(port = 8080, workers = 4, "listening"); // structured fields, not just text
    login("ana", "hunter2");
    login("bo", "123456");

    let span = span!(Level::INFO, "request", id = 42);
    let _guard = span.enter(); // events below are inside this span
    error!(code = 503, "upstream unavailable");
}
