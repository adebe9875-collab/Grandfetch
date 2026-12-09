#!/usr/bin/env sh
set -eu
cargo build
./target/debug/grandfetch --help
./target/debug/grandfetch --config
