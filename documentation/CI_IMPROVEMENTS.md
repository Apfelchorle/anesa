# CI/CD Improvement Plan

> Last updated: 2026-12-05. Release gating, version check, clippy, audits, Dependabot,
> and dependency review are implemented; frontend unit tests remain open.

## Current state

- `.github/workflows/ci.yml`: runs on pull requests and pushes to `master`/`main`,
  checks the app version, and is reusable via `workflow_call`.
  - Frontend: `pnpm install --frozen-lockfile`, `sync`, `lint`, `gql:check`, `check`,
    `build`.
  - Bridge shim: `node src-tauri/tests/bridge-shim.mjs`.
  - Rust: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
    `cargo test --lib`.
  - Audit: `pnpm audit --audit-level high` + `cargo audit` (non-blocking for now).
- `.github/workflows/release.yml`: builds/publishes on `v*` tags or manual dispatch.
  It calls `ci.yml` first, pins Node, verifies the tag matches the app version, and
  uploads bundle artifacts.
- `.github/workflows/changelog.yml`: regenerates `CHANGELOG.md` on push to `master`.
- `.github/workflows/dependency-review.yml`: reviews dependency changes on PRs.
- `.github/dependabot.yml`: weekly Cargo, npm, and GitHub Actions updates.
- Frontend unit tests: Vitest (`pnpm run test:unit`) covering `images.ts` and
  `watchProgress.ts`, run in CI.
- GitHub reports 13 pre-existing Dependabot alerts on `master` (1 critical, 4 high,
  8 moderate). Triage them separately; `pnpm audit` currently reports 2 high,
  8 moderate, and 1 low in the interface tree (the `ip` advisory has no patched
  version, so it needs a parent-dependency decision).

## Remaining improvements

### 1. Quality gates

- Keep `cargo clippy --all-targets -- -D warnings` green.
- Triage the remaining advisories, then make the audit job blocking.
- Add `cargo test --doc` if doctests become meaningful.

### 2. Harden release workflow

- Pin third-party actions to SHAs (Dependabot can keep them updated).
- Add Windows smoke-test automation before publishing a draft.

### 3. Supply chain

- Dependabot for Cargo + npm (weekly).
- Dependency review action on pull requests.

### 4. Testing

- Extend Vitest coverage (native shim, settings stores, subtitle helpers).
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
