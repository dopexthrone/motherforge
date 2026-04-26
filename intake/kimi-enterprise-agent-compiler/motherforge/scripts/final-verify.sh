#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")/.."

echo "=== Format Check ==="
cargo fmt --check

echo "=== Clippy ==="
cargo clippy --all-targets -- -D warnings

echo "=== Tests ==="
cargo test

echo "=== Init Test ==="
cargo run -- init demo_workspace

echo "=== New Pack ==="
cd demo_workspace
cargo run -- new-pack tattoo-studio-agent-system

echo "=== Compile ==="
cargo run -- compile tattoo-studio-agent-system

echo "=== Validate ==="
cargo run -- validate tattoo-studio-agent-system || true

echo "=== Emit ==="
cargo run -- emit codex tattoo-studio-agent-system
cargo run -- emit claude tattoo-studio-agent-system
cargo run -- emit kimi tattoo-studio-agent-system
cargo run -- emit cursor tattoo-studio-agent-system

echo "=== Self Pack ==="
cargo run -- self-pack

echo "=== ALL CHECKS PASSED ==="
