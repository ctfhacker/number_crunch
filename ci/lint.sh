#!/usr/bin/env bash

set -eux -o pipefail

# Ensure the code is formatted properly 
cargo fmt --all -- --check || exit 1

# Check clippy lints
cargo clippy --all-targets -- --deny warnings || exit 1

# Build all targets
cargo build --all-targets || exit 1
