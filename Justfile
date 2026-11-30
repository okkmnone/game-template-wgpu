set windows-shell := ["cmd.exe", "/c"]

_default:
    just --list

check:
    cargo check
    cargo clippy

fmt:
    cargo fmt

debug: fmt
    cargo run

release: fmt
    cargo run --release
