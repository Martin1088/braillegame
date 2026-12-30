# Releasing

A release is a git tag. It is made from `develop`:

```
just release 0.2.0
```

You need [just](https://just.systems), Rust and a logged-in
[GitHub CLI](https://cli.github.com) (`gh auth login`).

## What the script does

1. Stops unless `develop` is checked out, clean and in sync with GitHub, the
   tag is new, the tests pass and `Unreleased` in `CHANGELOG.md` has entries.
2. Sets the version in `Cargo.toml` and `Cargo.lock`.
3. Renames `Unreleased` in the changelog to the version and date, drops empty
   headings and opens a fresh `Unreleased` block.
4. Commits, pushes `develop`, and opens and merges a PR into `main`.
5. Tags the merge commit on `main` as `v0.2.0` and pushes the tag.

The tag starts `.github/workflows/release.yml`. It drafts a GitHub release with
the changelog section, runs the tests, attaches the Linux and macOS downloads
with their checksums, and publishes the release only when both are there.

A version such as `0.3.0-rc1` is published as a pre-release.

## If something fails

- **The PR did not merge:** merge it by hand, then tag the new tip of `main` as
  `v0.2.0` and push the tag.
- **The release build failed:** re-run the failed jobs in GitHub Actions. The
  release stays an unpublished draft until then.

## The changelog

Write an entry under `Unreleased` in the same commit as the change it
describes. `just changes` shows what the next release will contain.
