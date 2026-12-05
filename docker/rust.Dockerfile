FROM rust:1.100.0
RUN rustup component add clippy rustfmt
LABEL rsx.managed=true
