#!/bin/sh
set -e

cd "$(dirname "$0")"
rm -rf bindings
export TS_RS_EXPORT_DIR="$(pwd)/bindings"
export TS_RS_LARGE_INT=number
cargo test --features ts_bindings
