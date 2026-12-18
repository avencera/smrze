# Publishing smrze

The `smrze` package contains a Node.js launcher with no runtime dependencies other than the matching optional binary package. It runs with install scripts disabled.

| Package directory         | Rust target                | File        |
| ------------------------- | -------------------------- | ----------- |
| `packages/darwin-arm64`   | `aarch64-apple-darwin`     | `smrze`     |
| `packages/linux-x64-gnu`  | `x86_64-unknown-linux-gnu` | `smrze`     |
| `packages/win32-x64-msvc` | `x86_64-pc-windows-msvc`   | `smrze.exe` |

## Commands

From the repository root, run `node npm/scripts/npm.mjs` followed by one of these commands. Use Node.js 18 or later.

- `version X.Y.Z` updates the root crate, Cargo lockfile, four npm versions and three exact optional dependency pins. Cargo needs a local dependency cache.
- `check-versions [vX.Y.Z]` compares the manifests and pins with the optional tag.
- `stage <target> <bin-dir>` copies a local build and the license into the packages. For example, run `node npm/scripts/npm.mjs stage x86_64-unknown-linux-gnu target/release` after a Linux release build.
- `smoke` packs the staged host package and launcher. It tests local and global installs without install scripts and checks the missing package error.
- `prepare vX.Y.Z` uses the authenticated GitHub CLI, tar and unzip to download and check the three release archives. It verifies the host version and records binary digests in `npm/.prepared.json`.
- `publish` checks the prepared files and publishes missing versions in platform-first order. Prereleases use `rc` or `next`. The GitHub workflow accepts stable tags only.

## First release

1. Create the `smrze` organization on npm. Give the publishing account access to `@smrze` and confirm that it can publish the unscoped `smrze` package.
2. In GitHub repository settings, create the `npm` and `crates-io` environments. Require approval for the first registry jobs so the GitHub release can finish before registry setup.
3. After the tag build publishes the GitHub release, check out that tag. Run `npm login`, then `node npm/scripts/npm.mjs prepare v0.2.0` and `node npm/scripts/npm.mjs smoke`. From an interactive terminal, publish in this order. Complete each npm authentication prompt.

   ```sh
   (cd npm/packages/darwin-arm64 && npm publish --access public)
   (cd npm/packages/linux-x64-gnu && npm publish --access public)
   (cd npm/packages/win32-x64-msvc && npm publish --access public)
   (cd npm/packages/smrze && npm publish --access public)
   ```

4. For each of the four packages, add a GitHub Actions trusted publisher in npm settings. Set owner `avencera`, repository `smrze`, workflow filename `release.yml` and environment `npm`. Allow direct `npm publish`.
5. For the first crate release, use `cargo login` and `cargo publish --locked` from a clean checkout of the tag. Add the same GitHub repository and workflow as a trusted publisher on crates.io with environment `crates-io`.
6. Approve the pending jobs. Both registries skip existing versions. Later tags use GitHub OIDC without stored registry tokens. To retry registry jobs for an existing published release, run **Release** manually with its tag.
