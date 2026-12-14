# CI/CD Improvement Plan

> Last updated: 2026-12-06. Release gating, version check, clippy, audit jobs,
> Dependabot, dependency review, and frontend unit tests are implemented. The audit
> jobs stay non-blocking until the existing advisories are triaged.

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
- Frontend unit tests: Vitest (`pnpm run test:unit`) covering `images.ts`,
  `watchProgress.ts`, and release notifications, run in CI.
- GitHub reports 11 pre-existing Dependabot alerts on the default branch (2 high,
  8 moderate, 1 low). `pnpm audit` in `interface/` currently reports 12 (3 high,
  8 moderate, 1 low), including the `ip` advisory with no patched version, so
  `rollup`/tracker parent-dependency decisions are still needed.

## Remaining improvements

### 1. Quality gates

- Keep `cargo clippy --all-targets -- -D warnings` green.
- Triage the remaining advisories, then make the audit jobs blocking.
- Add `cargo test --doc` if doctests become meaningful.

### 2. Harden release workflow

- Pin third-party actions to SHAs (Dependabot can keep them updated).
- Add Windows smoke-test automation before publishing a draft.

### 3. Supply chain

- Dependabot for Cargo + npm (weekly).
- Dependency review action on pull requests.

### 4. Testing

- Extend Vitest coverage (settings stores, subtitle helpers, notification providers,
  casting state).
- Rust integration tests for `proxy_fetch` and command validation.
- E2E smoke tests later.

### 5. Changelog & release notes

- Run changelog only on release tags.
- Use release-drafter or auto-generated notes.

### 6. Observability

- Upload test results/coverage.
- Add a CI status badge to the README.

## Next CI PRs

1. Triage the 12 interface advisories and make `cargo audit`/`pnpm audit` blocking.
2. Pin third-party actions to SHAs and keep Dependabot updating them.
3. Extend Vitest coverage around M2 tracking/notifications and casting.
4. Upload test/coverage results and add a CI badge to the README.
