set shell := ["bash", "-cu"]

_default:
    just --list

build:
    cargo build

check:
    cargo check

clean:
    cargo clean

clippy:
    cargo clippy -- -A warnings

fix:
    cargo fix --allow-dirty

fmt:
    cargo fmt

debug: fmt
    cargo run

release: fmt
    cargo run --release

verify:
    cargo test --workspace --all-features
    cargo clippy --workspace --all-targets --all-features -- -D warnings
