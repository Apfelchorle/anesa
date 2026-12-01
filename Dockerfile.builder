# syntax=docker/dockerfile:1
FROM ubuntu:22.04

ENV DEBIAN_FRONTEND=noninteractive

# Linux Tauri system dependencies + Windows cross-compilation toolchain
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    curl \
    wget \
    file \
    clang \
    llvm \
    lld \
    nsis \
    pkg-config \
    patchelf \
    ca-certificates \
    xz-utils \
    libssl-dev \
    libwebkit2gtk-4.1-dev \
    libjavascriptcoregtk-4.1-dev \
    libsoup-3.0-dev \
    libgtk-3-dev \
    libxdo-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev \
    && rm -rf /var/lib/apt/lists/*

# Node.js 20 LTS
RUN curl -fsSL https://deb.nodesource.com/setup_20.x | bash - \
    && apt-get install -y --no-install-recommends nodejs \
    && rm -rf /var/lib/apt/lists/*

# pnpm (matches interface/package.json packageManager)
RUN npm install -g pnpm@10.28.0

# Rust toolchain (baked into the image; registry/git caches are mounted at runtime)
ENV RUSTUP_HOME=/usr/local/rustup
ENV CARGO_HOME=/usr/local/cargo
ENV PATH=/usr/local/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable \
    && rustup target add x86_64-pc-windows-msvc

# cargo-xwin drives the Windows (MSVC) cross-build; Windows SDK is fetched on demand
# into XWIN_CACHE_DIR (mounted as a persistent volume at runtime).
RUN cargo install --locked cargo-xwin

ENV XWIN_CACHE_DIR=/root/.xwin-cache

WORKDIR /app
CMD ["bash"]