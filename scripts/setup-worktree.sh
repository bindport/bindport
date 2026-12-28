#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

is_trusted() { (cd "$1" && mise trust --show) | grep -q '/mise\.toml: trusted$'; }

# Trust does not always carry over to worktrees. Reuse the main checkout's
# approval only when the config is byte-identical.
if ! is_trusted .; then
  main="$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")"
  if is_trusted "$main" && cmp -s "$main/mise.toml" mise.toml; then
    mise trust mise.toml
  else
    echo "setup-worktree: review mise.toml, run 'mise trust' here, then rerun $0" >&2
    exit 1
  fi
fi

mise install --locked
# cargo-llvm-cov stops to ask before installing this, which hangs unattended runs.
mise exec -- rustup component add llvm-tools-preview
mise exec -- cargo fetch --locked
