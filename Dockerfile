# MotherForge Build Environment
FROM rust:1.75-slim-bookworm

WORKDIR /usr/src/motherforge

# Install dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests first for layer caching
COPY Cargo.toml .

# Copy source code
COPY src ./src
COPY tests ./tests
COPY examples ./examples
COPY docs ./docs
COPY scripts ./scripts
COPY README.md .
COPY AGENTS.md .
COPY CLAUDE.md .

# Build release binary
RUN cargo build --release

# Run tests and quality checks
RUN cargo fmt --check
RUN cargo clippy --all-targets -- -D warnings
RUN cargo test

# Create workspace and test commands
RUN cargo run --release -- init /tmp/demo_workspace
RUN cd /tmp/demo_workspace && \
    /usr/src/motherforge/target/release/motherforge new-pack tattoo-studio && \
    /usr/src/motherforge/target/release/motherforge compile tattoo-studio && \
    /usr/src/motherforge/target/release/motherforge validate tattoo-studio || true && \
    /usr/src/motherforge/target/release/motherforge emit codex tattoo-studio && \
    /usr/src/motherforge/target/release/motherforge emit claude tattoo-studio && \
    /usr/src/motherforge/target/release/motherforge emit kimi tattoo-studio && \
    /usr/src/motherforge/target/release/motherforge emit cursor tattoo-studio && \
    /usr/src/motherforge/target/release/motherforge self-pack

# Final binary location
RUN cp /usr/src/motherforge/target/release/motherforge /usr/local/bin/

ENTRYPOINT ["motherforge"]
