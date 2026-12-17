#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

unset BASH_ENV

if [[ $# -lt 2 ]]; then
  echo "Usage: bash tools/capstudio-commit.sh \"<commit message>\" <path1> [path2 ...]" >&2
  exit 2
fi

COMMIT_MSG="$1"
shift

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

exec 9>/tmp/capstudio-git.lock
flock -w 120 9

git add -- "$@"
if git diff --cached --quiet; then
  echo "==> No staged changes to commit for: $*"
  exit 0
fi

git commit -m "$COMMIT_MSG"
echo "==> Committed cleanly: $COMMIT_MSG"
