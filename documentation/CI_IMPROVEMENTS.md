# CI/CD Improvement Plan

> Last updated: 2026-12-03. Phase 0 implemented the first slice; the rest is still open.

## Current state

- `.github/workflows/ci.yml`: runs on pull requests and pushes to `master`/`main`.
  - Frontend: `pnpm install --frozen-lockfile`, `sync`, `lint`, `gql:check`, `check`,
    `build`.
  - Bridge shim: `node src-tauri/tests/bridge-shim.mjs`.
  - Rust: `cargo fmt --check`, `cargo test --lib`.
- `.github/workflows/release.yml`: builds/publishes on `v*` tags or manual dispatch
  (no longer on every `master` push). Still runs tests before the Tauri build.
- `.github/workflows/changelog.yml`: regenerates `CHANGELOG.md` on push to `master`.
- No clippy gate, dependency audit, dependency review, or frontend unit tests yet.
- `.github/dependabot.yml` is not present; GitHub reports 11 pre-existing Dependabot
  alerts on `master` (1 critical, 2 high, 8 moderate). Tracked under Supply chain below;
  triage separately from Phase 0.

## Remaining improvements

### 1. Quality gates

- Add `cargo clippy` once the existing warnings are cleaned up; do not start with
  `-D warnings`.
- Add `cargo audit` and `pnpm audit` jobs.
- Add `cargo test --doc` if doctests become meaningful.

### 2. Harden release workflow

- Gate publish on CI success (`needs: [ci]`).
- Pin the Node version instead of `lts/*`.
- Upload build artifacts.
- Consider pinning third-party actions to SHAs.

### 3. Supply chain

- Dependabot for Cargo + npm (weekly).
- Dependency review action on pull requests.

### 4. Testing

- Frontend unit tests (Vitest) for `images.ts`, the native shim, and settings stores.
- Rust integration tests for `proxy_fetch` and command validation.
- E2E smoke tests later.

### 5. Changelog & release notes

- Run changelog only on release tags.
- Use release-drafter or auto-generated notes.

### 6. Observability

- Upload test results/coverage.
- Add a CI status badge to the README.

## Next CI PRs

1. Clean up clippy warnings, then add a non-blocking clippy job.
2. Add `.github/dependabot.yml` and dependency review.
3. Add the first frontend unit tests and wire them into `ci.yml`.
