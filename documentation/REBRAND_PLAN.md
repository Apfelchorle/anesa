# Rebrand plan

> Status: interim `Anesa` naming applied in the PR #37 branch; final name pending.
> Last updated: 2026-12-06.
>
> The app started as a Tauri port of Hayase’s interface. The repository, bundle
> identifier, and docs already use **Anesa**, while several user-facing strings and
> release artifacts still say **Hayase**. This plan separates safe, reversible naming
> work from changes that affect OAuth, packaging, or external services.

## 1. Name candidates

No trademark, domain, package-registry, or app-store availability check has been done
for these names. Treat the list as a starting point, not legal clearance.

| Name | Meaning / association | Fit | Risk |
|---|---|---|---|
| **Anesa** (current) | Existing repo and bundle identifier; short, pronounceable | **Recommended interim/final default** | No migration cost; meaning is neutral rather than anime-specific |
| **Miru** | Japanese “to watch” | Very on-theme; short | Heavily used by existing anime apps/services |
| **Kaze** | “Wind”; short and brandable | Good logo/mark potential | Generic; likely used in unrelated software |
| **Yume** | “Dream” | Soft, memorable | Crowded across games/apps |
| **Tsukimi** | “Moon viewing” | Distinctive, visual identity | Longer; more typing; may be unfamiliar |
| **Hikari** | “Light” | Positive, easy to pronounce | Common in anime branding |

Recommendation: **keep Anesa for now.** It is already on the repository, bundle
identifier, docs, and PR history; changing it again multiplies migration work without
a confirmed better option. If the user wants a more distinctive brand, shortlist
**Miru** and **Tsukimi** and check trademark, domain, GitHub org, and package names
before touching artifacts.

## 2. What is already safe to change

These strings are internal/user-facing but do not affect OAuth or third-party
protocols. The first tail slice changes them to **Anesa**:

- `src-tauri/tauri.conf.json`: `productName`, `shortDescription`, `longDescription`
- `interface/src/app.html`: `<title>`
- `src-tauri/src/lib.rs`: window title
- `src-tauri/src/tray.rs`: menu label and tooltip
- `src-tauri/src/net/mod.rs`: user agent
- `src-tauri/src/torrent/rqbit.rs`: tracker client name
- `src-tauri/src/net/nat.rs`: NAT mapping label
- `src-tauri/capabilities/default.json`: description
- `src-tauri/Cargo.toml`: package description (package name stays `hayase-tauri`)
- `.github/workflows/release.yml`: release name

## 3. Must keep for compatibility

| Item | Why |
|---|---|
| `hayase://` scheme (with `anesa://`) | OAuth redirect URIs for AniList/MAL and deep links; removing it breaks existing logins |
| Bundle identifier `com.github.apfelchorle.anesa` | Changing it resets app data and breaks upgrades |
| `hayase.ani.zip` referer | Third-party AniZip endpoint requires that referer |
| `hayase.local` mDNS host | Remote-access protocol and client expectation |
| `hayase.watch` W2G invite parsing | External service URLs, not local branding |
| IRC channel `#hayase-4e63ad915` | Community channel; rename only when a replacement exists and users are migrated |
| `localStorage` keys | Renaming without a migration loses settings/progress; stale keys are harmless |
| AniList custom list `Watched using Hayase` | Existing entries use this list name; renaming creates a second list and breaks detection |
| Cargo package `hayase-tauri` | Internal crate/CI path; renaming is churn with no user benefit |

Longer term, introduce `anesa://` as the preferred OAuth redirect while keeping
`hayase://` registered indefinitely. Coordinate with the OAuth provider before making
it the only redirect.

## 4. Pending inventory

- App icon and bundle artwork (check whether the current icon is Hayase-derived).
- Screenshots and README prose that mention Hayase.
- Website/domain and download links (`hayase.watch` is still used by Discord RPC and
  docs).
- Discord RPC app name/buttons and sponsor URL (`github.com/sponsors/ThaUnknown` is the
  upstream author, not this project).
- AniList/MAL/Kitsu/SIMKL OAuth app names and redirect URIs.
- Tray/notification app name on each OS.
- Installer/package names (`Hayase_6.5.68_*` and `Hayase-6.5.68-*` assets) for the
  next release.
- Translations (`README.ar.md`, `README.ja.md`) and docs screenshots.
- Error messages, log prefixes, and crash-report labels.
- Debug export filenames (`hayase-*` → `anesa-*`); no compatibility requirement.
- User-agent strings embedded in external requests.

## 5. Phases

1. **Interim naming (this PR):** apply Anesa to the safe strings in §2; keep all
   compatibility aliases. No artifact/package rename.
2. **Name decision (user):** choose Anesa or a shortlisted candidate after
   availability checks.
3. **Brand assets:** icon, wordmark, screenshots, README, website/download page.
4. **External services:** OAuth app names/redirects, Discord RPC, IRC replacement.
5. **Artifact migration:** package/product names, installer filenames, release names,
   update/release URLs. Bump the version so old and new installs can coexist during
   migration; document the data path.
6. **Legacy cleanup:** remove remaining user-facing Hayase strings that are not
   compatibility requirements.

## 6. Verification

- `node src-tauri/tests/bridge-shim.mjs` (bridge contract unchanged).
- `pnpm run check`, lint, unit tests, production build.
- `node scripts/version.mjs --check`.
- Inspect the next release draft’s asset names and installers on Windows first.
- Do not claim OAuth/deep-link behavior is verified without a GUI/platform test.
