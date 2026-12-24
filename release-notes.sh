#!/usr/bin/env bash
#
# Prints the changelog section of one version, without its heading.
#
#   ./release-notes.sh 0.2.0

set -euo pipefail
cd "$(dirname "$0")"

awk -v heading="## [${1:?version missing}] - " '
    index($0, heading) == 1 { inside = 1; next }
    /^## \[/ { inside = 0 }
    inside { lines[++n] = $0; if ($0 !~ /^[[:space:]]*$/) { if (!first) first = n; last = n } }
    END { if (first) for (i = first; i <= last; i++) print lines[i] }
' CHANGELOG.md
