FROM rust:1.100.0
RUN rustup component add clippy rustfmt \
 && rustup target add wasm32-unknown-unknown thumbv7em-none-eabihf
LABEL rsx.managed=true
