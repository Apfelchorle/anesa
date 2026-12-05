# CI/CD Improvement Plan

> Last updated: 2026-12-05. The release pipeline, version check, and clippy gate are
> implemented; audits, Dependabot, and frontend tests remain open.

## Current state

- `.github/workflows/ci.yml`: runs on pull requests and pushes to `master`/`main`,
  checks the app version, and is reusable via `workflow_call`.
  - Frontend: `pnpm install --frozen-lockfile`, `sync`, `lint`, `gql:check`, `check`,
    `build`.
  - Bridge shim: `node src-tauri/tests/bridge-shim.mjs`.
  - Rust: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
    `cargo test --lib`.
- `.github/workflows/release.yml`: builds/publishes on `v*` tags or manual dispatch.
  It calls `ci.yml` first, pins Node, verifies the tag matches the app version, and
  uploads bundle artifacts.
- `.github/workflows/changelog.yml`: regenerates `CHANGELOG.md` on push to `master`.
- No dependency audit, dependency review, or frontend unit tests yet.
- `.github/dependabot.yml` is not present; GitHub reports 13 pre-existing Dependabot
  alerts on `master` (1 critical, 4 high, 8 moderate). Tracked under Supply chain
  below; triage separately from the release/CI work.

## Remaining improvements

### 1. Quality gates

- Keep `cargo clippy --all-targets -- -D warnings` green.
- Add `cargo audit` and `pnpm audit` jobs.
- Add `cargo test --doc` if doctests become meaningful.

### 2. Harden release workflow

- Pin third-party actions to SHAs (Dependabot can keep them updated).
- Add Windows smoke-test automation before publishing a draft.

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
