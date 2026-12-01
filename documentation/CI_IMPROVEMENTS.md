# CI/CD Improvement Plan

## Current state
- `release.yml`: builds/publishes on push to master/main or v* tags (macOS ×2, Ubuntu, Windows). Runs `cargo test --lib`, bridge shim, then builds.
- `changelog.yml`: regenerates CHANGELOG.md on push to master.
- No PR gating, no lint/typecheck in CI, no fmt/clippy, no security audit, no pnpm cache.

## Target improvements

### 1. Add `ci.yml` (PR + push gating)
- Trigger on `pull_request` and `push` to master/main/feature branches.
- Jobs: frontend (lint, check, build), rust (fmt --check, clippy, test --lib, test --doc), bridge shim, audit (cargo audit, pnpm audit).
- Cache pnpm store + cargo (swatinem/rust-cache).

### 2. Harden release workflow
- Gate publish on CI success (`needs: [ci]`).
- Pin node version (not `lts/*`).
- Add fmt/clippy before build.
- Upload build artifacts.

### 3. Supply chain
- Dependabot for cargo + npm (weekly).
- Dependency review action on PRs.
- Pin third-party actions to SHA.

### 4. Quality gates
- Enforce `cargo fmt`, `clippy`, `eslint`, `svelte-check`.
- Conventional commits / semantic PR titles.

### 5. Testing
- Frontend unit tests (Vitest) for images.ts, native shim.
- Rust integration tests for proxy_fetch/commands.
- E2E smoke tests (later).

### 6. Changelog & release notes
- Run changelog only on release tags.
- Use release-drafter or auto-generated notes.

### 7. Observability
- Upload test results/coverage.
- Status badge in README.

## Suggested first PR
1. Create `.github/workflows/ci.yml`.
2. Fix pre-existing fmt + svelte-check errors.
3. Add `.github/dependabot.yml`.
