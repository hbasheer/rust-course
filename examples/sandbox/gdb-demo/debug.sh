#!/usr/bin/env bash
# Build with debug info, then drive rust-gdb in batch mode (rust-gdb adds Rust pretty printers).
set -euo pipefail
cargo build -q
"$(rustc --print sysroot)/bin/rust-gdb" -q -batch \
  -ex "set disable-randomization off" \
  -ex "break gdb_demo::checkout" \
  -ex run \
  -ex "print *cart" \
  -ex "print cart.items" \
  -ex "print cart.coupon" \
  -ex next -ex next \
  -ex "info locals" \
  -ex finish \
  "${CARGO_TARGET_DIR:-target}/debug/gdb-demo" 2>&1 \
  | grep -v -E '0x[0-9a-f]+|libthread_db|^$' # drop lines with memory addresses, which change every run
