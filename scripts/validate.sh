#!/usr/bin/env bash
set -euo pipefail
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

echo '==> cargo fmt'
cargo fmt --all -- --check

echo '==> plugin contracts'
cargo run -p amigo-plugin-check -- validate --workspace --plugins plugins

echo '==> architecture dependencies'
# python3 can resolve to the Windows Store alias, which fails instead of running.
python_bin=''
for candidate in python3 python; do
  if command -v "$candidate" >/dev/null 2>&1 && "$candidate" -c 'import sys; sys.exit(sys.version_info[0] != 3)' >/dev/null 2>&1; then
    python_bin="$candidate"
    break
  fi
done
if [ -z "$python_bin" ]; then echo 'Python 3 is required for architecture dependency lint' >&2; exit 1; fi
"$python_bin" scripts/architecture-lint.py

echo '==> workspace check'
cargo check --workspace --all-targets

echo '==> game launcher without NPR/Tauri/playground'
cargo check -p amigo-launcher --no-default-features --features game

echo '==> clippy critical crates'
cargo clippy \
  -p amigo-runtime \
  -p amigo-plugin-api \
  -p amigo-plugin-index \
  -p amigo-plugin-loader \
  -p amigo-render-api \
  -p amigo-scripting-rhai \
  -p amigo-font \
  -p amigo-render-wgpu \
  -p amigo-runtime-bundles \
  -p amigo-app \
  -p amigo-scene \
  --all-targets -- -D warnings

echo '==> contract tests'
cargo test \
  -p amigo-plugin-api \
  -p amigo-plugin-index \
  -p amigo-plugin-loader \
  -p amigo-render-api \
  -p amigo-scripting-rhai
