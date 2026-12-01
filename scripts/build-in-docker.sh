#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
IMAGE_NAME="tauri-cross-builder"
REBUILD=0
TARGET=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --rebuild) REBUILD=1; shift ;;
    linux|windows|all) TARGET="$1"; shift ;;
    *) echo "Unknown argument: $1" >&2; exit 1 ;;
  esac
done

TARGET="${TARGET:-all}"

# Build the image if missing or when --rebuild is requested.
if [[ $REBUILD -eq 1 ]] || ! docker image inspect "$IMAGE_NAME" >/dev/null 2>&1; then
  docker build -f "$ROOT_DIR/Dockerfile.builder" -t "$IMAGE_NAME" "$ROOT_DIR"
fi

HOST_UID="$(id -u)"
HOST_GID="$(id -g)"

run_in_container() {
  local cmd="$1"
  docker run --rm \
    -v "$ROOT_DIR:/app" \
    -v "tauri-cargo-registry:/usr/local/cargo/registry" \
    -v "tauri-cargo-git:/usr/local/cargo/git" \
    -v "tauri-pnpm-store:/root/.local/share/pnpm/store" \
    -v "tauri-xwin-cache:/root/.xwin-cache" \
    -e "HOST_UID=$HOST_UID" \
    -e "HOST_GID=$HOST_GID" \
    -e "XWIN_CACHE_DIR=/root/.xwin-cache" \
    -w /app \
    "$IMAGE_NAME" \
    bash -lc "$cmd"
}

# Common build prefix: build the SvelteKit frontend first, then install app deps.
COMMON="cd /app/interface && pnpm install --frozen-lockfile && pnpm build && cd /app && pnpm install --frozen-lockfile"

case "$TARGET" in
  linux)
    run_in_container "${COMMON} && pnpm tauri build && chown -R \$HOST_UID:\$HOST_GID /app/src-tauri/target /app/node_modules /app/interface/node_modules /app/interface/build"
    ;;
  windows)
    run_in_container "${COMMON} && pnpm tauri build -- --runner cargo-xwin --target x86_64-pc-windows-msvc && chown -R \$HOST_UID:\$HOST_GID /app/src-tauri/target /app/node_modules /app/interface/node_modules /app/interface/build"
    ;;
  all)
    run_in_container "${COMMON} && pnpm tauri build && pnpm tauri build -- --runner cargo-xwin --target x86_64-pc-windows-msvc && chown -R \$HOST_UID:\$HOST_GID /app/src-tauri/target /app/node_modules /app/interface/node_modules /app/interface/build"
    ;;
  *)
    echo "Unknown target: $TARGET (expected: linux, windows, or all)" >&2
    exit 1
    ;;
esac