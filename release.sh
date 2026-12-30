#!/usr/bin/env bash
#
# Cuts a release from the terminal: version, changelog, commit, PR into main
# and tag. The downloads are not built here - pushing the tag starts
# .github/workflows/release.yml, which builds them and publishes the release.
#
#   just release 0.2.0
#
# Every check that can fail does so before anything is written, and each abort
# says what to do instead. See docs/releasing.md.
#
# Environment overrides: RELEASE_BRANCH (default develop), MAIN_BRANCH (main),
# REMOTE (origin), ALLOW_EMPTY_CHANGELOG=1 to release with an empty Unreleased
# section.

set -euo pipefail

RELEASE_BRANCH="${RELEASE_BRANCH:-develop}"
MAIN_BRANCH="${MAIN_BRANCH:-main}"
REMOTE="${REMOTE:-origin}"
CHANGELOG="CHANGELOG.md"

die() {
    echo "release: $1" >&2
    exit 1
}

[ "$#" -eq 1 ] || die "usage: just release <version>, e.g. just release 0.2.0"

VERSION="$1"
TAG="v${VERSION}"
DATE="$(date +%Y-%m-%d)"

# --- checks ------------------------------------------------------------------

grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$' <<< "$VERSION" \
    || die "'$VERSION' is not a version like 0.2.0 (leave the leading v off)"

cd "$(git rev-parse --show-toplevel)"

command -v gh >/dev/null 2>&1 || die "gh (GitHub CLI) is required to open and merge the PR"
gh auth status >/dev/null 2>&1 || die "gh is not logged in - run 'gh auth login'"

branch="$(git rev-parse --abbrev-ref HEAD)"
[ "$branch" = "$RELEASE_BRANCH" ] \
    || die "on '$branch', releases are cut from '$RELEASE_BRANCH' (git switch $RELEASE_BRANCH)"

if [ -n "$(git status --porcelain)" ]; then
    git status --short >&2
    die "working tree is not clean - commit or stash the above first"
fi

echo "Fetching $REMOTE"
git fetch --quiet --tags "$REMOTE" || die "could not fetch from $REMOTE"

if git rev-parse -q --verify "refs/tags/$TAG" >/dev/null; then
    die "tag $TAG already exists"
fi

for b in "$RELEASE_BRANCH" "$MAIN_BRANCH"; do
    git rev-parse -q --verify "refs/remotes/$REMOTE/$b" >/dev/null \
        || die "$REMOTE has no branch '$b'"
done

[ "$(git rev-parse HEAD)" = "$(git rev-parse "$REMOTE/$RELEASE_BRANCH")" ] \
    || die "$RELEASE_BRANCH differs from $REMOTE/$RELEASE_BRANCH - pull or push first"

grep -q '^## \[Unreleased\]' "$CHANGELOG" \
    || die "$CHANGELOG has no '## [Unreleased]' section to release"

# The body of Unreleased: everything up to the next version heading.
unreleased="$(awk '/^## \[Unreleased\]/ { inside = 1; next } /^## \[/ { inside = 0 } inside' "$CHANGELOG")"
entries="$(echo "$unreleased" | grep -v '^###' | grep -v '^[[:space:]]*$' || true)"

if [ -z "$entries" ] && [ "${ALLOW_EMPTY_CHANGELOG:-}" != "1" ]; then
    die "Unreleased is empty - write the entries first, or set ALLOW_EMPTY_CHANGELOG=1"
fi

echo "Running the tests"
cargo test --quiet --locked >/dev/null || die "the tests fail - run 'just check'"

echo "Releasing $TAG from $RELEASE_BRANCH ($(git rev-parse --short HEAD))"

# --- version -----------------------------------------------------------------

# Replaces the version line that follows this package's name line.
set_version() {
    awk -v version="$VERSION" '
        /^name = / { ours = ($0 == "name = \"braillegame\"") }
        ours && /^version = / { $0 = "version = \"" version "\""; ours = 0 }
        { print }
    ' "$1" > "$1.tmp"
    mv "$1.tmp" "$1"
}

set_version Cargo.toml
set_version Cargo.lock

# --- changelog ---------------------------------------------------------------

# Rename Unreleased to the release and open a fresh Unreleased block above it.
awk -v version="$VERSION" -v date="$DATE" '
    function emit(line, fresh) { lines[++n] = line; scaffold[n] = fresh }

    /^## \[Unreleased\]/ && !replaced {
        emit("## [Unreleased]", 1)
        emit("", 1)
        emit("### Added", 1)
        emit("", 1)
        emit("### Changed", 1)
        emit("", 1)
        emit("### Fixed", 1)
        emit("", 1)
        emit("## [" version "] - " date, 1)
        replaced = 1
        next
    }
    { emit($0, 0) }

    END {
        for (i = 1; i <= n; i++) {
            # An empty "### Fixed" under a shipped version claims a category
            # that had nothing in it. The new Unreleased block is exempt: there
            # the empty headings are the scaffolding to write into.
            if (lines[i] ~ /^### / && !scaffold[i]) {
                empty = 1
                for (j = i + 1; j <= n; j++) {
                    if (lines[j] ~ /^#/) break
                    if (lines[j] !~ /^[[:space:]]*$/) { empty = 0; break }
                }
                if (empty) {
                    # Drop the blank line that followed the heading too.
                    if (lines[i + 1] ~ /^[[:space:]]*$/) i++
                    continue
                }
            }
            print lines[i]
        }
    }
' "$CHANGELOG" > "$CHANGELOG.tmp"
mv "$CHANGELOG.tmp" "$CHANGELOG"

# --- commit ------------------------------------------------------------------

git add Cargo.toml Cargo.lock "$CHANGELOG"
git commit --quiet -m "chore(release): $VERSION"
echo "Committed chore(release): $VERSION"

notes="$(./release-notes.sh "$VERSION")"

git push --quiet "$REMOTE" "$RELEASE_BRANCH" || die "pushing $RELEASE_BRANCH failed"
echo "Pushed $RELEASE_BRANCH to $REMOTE"

# --- merge into main via PR --------------------------------------------------

pr_url="$(gh pr create --base "$MAIN_BRANCH" --head "$RELEASE_BRANCH" \
    --title "chore(release): $VERSION" --body "${notes:-Release $VERSION.}")" \
    || die "opening the PR from $RELEASE_BRANCH into $MAIN_BRANCH failed - $RELEASE_BRANCH is pushed, open it by hand"
echo "Opened $pr_url"

gh pr merge "$pr_url" --merge --delete-branch=false \
    || die "merging $pr_url failed - merge it by hand, then tag $MAIN_BRANCH's new tip as $TAG and push the tag (see docs/releasing.md)"
echo "Merged into $MAIN_BRANCH"

# --- tag main's merge commit -------------------------------------------------

git fetch --quiet "$REMOTE" "$MAIN_BRANCH" \
    || die "fetching $MAIN_BRANCH after the merge failed - $pr_url is merged, tag it by hand"
merge_sha="$(git rev-parse "$REMOTE/$MAIN_BRANCH")"

# --cleanup=verbatim: the section headings start with '#', which git would
# otherwise strip from the message as comments.
printf '%s\n\n%s\n' "$TAG" "$notes" | git tag -a "$TAG" --cleanup=verbatim -F - "$merge_sha"
git push --quiet "$REMOTE" "$TAG" || die "pushing $TAG failed - the release build starts on this push"
echo "Tagged $TAG on $MAIN_BRANCH and pushed it"

# Fast-forward the local main if there is one. Never worth failing over.
git fetch --quiet "$REMOTE" "$MAIN_BRANCH:$MAIN_BRANCH" 2>/dev/null \
    || echo "Local $MAIN_BRANCH was not updated"

echo "Done. GitHub Actions now builds the downloads and publishes the release."
