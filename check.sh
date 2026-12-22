#!/bin/sh
# Every check of this project.
set -e
cd "$(dirname "$0")"
cargo fmt --check -p ok_doa2_pak_builder -p doa2_pak
cargo clippy --workspace --all-targets --release -- -D warnings
sh build_logic.sh --check
cargo test --workspace --release
