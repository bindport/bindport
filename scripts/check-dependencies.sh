#!/usr/bin/env bash
set -euo pipefail

for package in yaml_serde libyaml-rs; do
  if cargo tree --locked -p "$package" >/dev/null 2>&1; then
    echo "banned dependency present: $package" >&2
    exit 1
  fi
done

for package in ryu serde_yaml_ng unsafe-libyaml; do
  if ! cargo tree --locked -p "$package" >/dev/null 2>&1; then
    echo "required dependency missing: $package" >&2
    exit 1
  fi
done

zmij_graph="$(cargo tree --locked --workspace --all-features --target all \
  --invert zmij --depth 1 --prefix none | cut -d ' ' -f 1)"
if [[ "$zmij_graph" != $'zmij\nserde_json' ]]; then
  printf 'zmij is allowed only through serde_json; found:\n%s\n' "$zmij_graph" >&2
  exit 1
fi
