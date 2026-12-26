# Contributing to Rusty Settings

Rusty Settings is open source (MIT) and contributions are welcome - bug
reports, new settings for the catalog, UI polish, docs, translations.

## How it works

1. **Fork** this repo and create a branch for your change.
2. Make your change, run the tests:
   ```
   cargo test
   cargo clippy -- -D warnings
   cargo fmt --check
   ```
3. Open a **Pull Request** against `main` describing what and why.
4. The maintainer (**@Anuj-j96**) reviews every PR. Nothing merges into
   `main` without his approval - if changes are requested, push updates
   to the same branch and it gets re-reviewed.
5. Once approved and merged, your change ships in the next release.

Nobody can push directly to `main`. That protects users: every line that
reaches a release has been verified first.

## Ground rules

- **Settings are data.** New settings go in the TOML catalog, not
  hardcoded UI. Include title, description, category, and the registry
  path/value or `ms-settings:` link.
- **Undo must work.** Every change is snapshotted before applying; if a
  value did not exist before, undo deletes it. Don't break that.
- **No silent failures.** Admin/HKLM settings stay badged and disabled
  until the elevated helper lands - never fake success.
- **No telemetry, no ads, no bundled junk.** Ever.
- Keep PRs small and focused; one topic per PR.
- Match the existing code style (`cargo fmt`).

## Good first contributions

- A missing Windows setting added to the catalog
- A wrong registry path or description fixed
- Screenshot/README improvements
- Testing on Windows 11 (maintainer is on Windows 10) and reporting
  what breaks

Questions? Open an issue. Thanks for helping build it.
