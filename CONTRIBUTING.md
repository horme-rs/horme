# Contributing

Horme owns connection lifetime and execution ergonomics. Prefer upstream Diesel
and Diesel-async functionality over copying query builders, macros, drivers,
transaction managers, or pool implementations into this repository.

Run the focused checks:

```text
cargo +nightly fmt --all -- --check
typos --config typos.toml
actionlint
cargo test --workspace --features sqlite-bundled,bb8 --locked
cargo check --workspace --no-default-features --locked
cargo check --workspace --all-targets --features postgres,mysql,sqlite-bundled,bb8 --locked
cargo clippy --workspace --all-targets --features postgres,mysql,sqlite-bundled,bb8,chrono,time,serde_json,uuid,numeric --locked -- -D warnings
```

On Windows, set `CARGO_TARGET_DIR=D:/BuildCache/horme/target` and point
`TEMP`, `TMP`, and any new Cargo/compiler caches to D: before building.
Verify `cargo metadata --no-deps --format-version 1` reports that target.
For local WSL builds use a verified D: mount at
`/mnt/d/BuildCache/horme/target`. Do not create a target directory in this
checkout, the user profile, or the C: drive.

SQLite tests use real databases and pools of size one. Regression coverage should
assert observable connection lifetime, transaction isolation, and cancellation
behavior rather than duplicate the wrapper's implementation.

## Continuous integration

The CI workflow runs on branch pushes, pull requests, and manual dispatches. It
also exposes `workflow_call` so the release workflow runs the same checks on the
tagged commit before publishing.

- Rustfmt uses nightly because `rustfmt.toml` enables unstable formatting options.
- Clippy treats warnings as errors and checks all targets with the backend and
  data-type features enabled.
- Typos uses the repository's `typos.toml`; actionlint validates both workflows.
- Tests run on Linux with stable and Rust 1.96.0 (the declared MSRV), and on
  Windows with stable. Both pool adapters and the executable example are covered.
- Documentation builds with warnings denied, and Cargo verifies the package.

The Windows job sets its target, Cargo cache, Rust toolchains, and temporary directories to D:
before installing tools or running Cargo. Its metadata check confirms the target.

## Releases

The `Release` workflow publishes on tags such as `v0.4.0` or `v0.5.0-rc.1`.
The tag must exactly equal `v` followed by `[workspace.package].version`.
A mismatch fails before the CI or publication jobs start.

Configure this once before the first automated release:

1. Create the GitHub Actions environment `crates-io`. If it restricts deployments,
   allow version tags matching `v*`.
2. In the `horme` crate's crates.io settings, add a GitHub
   [Trusted Publisher](https://crates.io/docs/trusted-publishing): owner
   `horme-rs`, repository `horme`, workflow `release.yml`, environment `crates-io`.
   Publishing requires ownership of the crate. If the crate is not yet registered,
   follow crates.io's current setup instructions for its first publication.

Authentication uses a temporary OIDC token from
`rust-lang/crates-io-auth-action`; no long-lived registry secret is needed.
GitHub Releases use the workflow's automatic `GITHUB_TOKEN`.

For each release:

1. Update the workspace version and any versioned documentation. Run Cargo without
   `--locked` once to refresh `Cargo.lock`, then run the checks above.
2. Commit and push the version change together with `Cargo.lock`.
3. Create and push the matching annotated tag, for example:

   ```text
   git tag -a v0.4.0 -m "horme 0.4.0"
   git push origin v0.4.0
   ```

The workflow validates the version, runs the full CI, verifies `cargo publish
--dry-run`, publishes to crates.io, and then creates a GitHub Release with
generated notes. Versions with a SemVer prerelease suffix become GitHub
prereleases and do not replace the latest stable release.

If the GitHub Release job fails after crates.io publication, use **Re-run failed
jobs**. A full rerun also accepts an existing publication after checking the
archive checksum and verifying Cargo's VCS metadata matches the tagged commit.
An existing version published from a different or dirty commit fails the release.
This also supports bootstrapping the initial publication with an existing Cargo
credential before Trusted Publishing can be configured. Published versions and
release tags should not be overwritten; use a new version for subsequent changes.
