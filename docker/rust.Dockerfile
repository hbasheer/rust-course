FROM rust:1.100.0
RUN rustup component add clippy rustfmt \
 && rustup target add wasm32-unknown-unknown thumbv7em-none-eabihf \
 && apt-get update && apt-get install -y --no-install-recommends gdb && rm -rf /var/lib/apt/lists/*
LABEL rsx.managed=true
