default:
    just --list

test:
    cargo test

dev:
    cargo run

lint:
    cargo clippy

ci:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

fmt:
    cargo fmt

# Regenerate src/generated/ from the vendored contracts
gen:
    python3 -I scripts/gen_endpoints.py
    cargo fmt

# Live smoke tests (network)
live:
    cargo test -- --ignored
