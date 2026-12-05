FROM rsx-rust:1.100.0
LABEL rsx.managed=true
ENV CARGO_TARGET_DIR=/cache/target-sandbox
WORKDIR /work
CMD ["sleep", "infinity"]
