#!/usr/bin/env bash
#
# rename.sh — one-shot rename of this template from `myproject` to a name
# of your choice. Run once after cloning, then delete the script.
#
# Usage:
#   ./rename.sh my-cool-project
#   ./rename.sh my_cool_project
#
# What it does:
#   1. Validates the new name is a legal cargo package name.
#   2. Computes the snake_case form (used as the crate import path).
#   3. Rewrites Cargo.toml's `name`, `[lib].name`, `[[bin]].name`, and
#      all matching strings in book.toml, mdbook docs, README.md, etc.
#   4. Rewrites every reference to `myproject` (the snake_case crate name)
#      in src/, tests/, benches/, docs/.
#   5. Leaves a final summary so you can review with `git status`.

set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "Usage: $0 <new-name>"
  exit 1
fi

NEW_NAME="$1"
OLD_NAME="myproject"

# Cargo package name: lowercase letters, digits, underscores, hyphens;
# cannot start with digit; not a reserved Rust keyword.
if ! [[ "$NEW_NAME" =~ ^[a-z][a-z0-9_-]*$ ]]; then
  echo "Error: '$NEW_NAME' must be a valid cargo package name" >&2
  echo "       (lowercase, digits, underscores, hyphens; cannot start with a digit)" >&2
  exit 1
fi

# The Rust *crate* name (used in source code and `use` statements) is the
# package name with hyphens replaced by underscores.
CRATE_NAME="${NEW_NAME//-/_}"

cd "$(dirname "$0")"

if ! grep -q "^name = \"${OLD_NAME}\"" Cargo.toml; then
  echo "Error: package name '${OLD_NAME}' not found in Cargo.toml — already renamed?" >&2
  exit 1
fi

# Wrapper around sed that handles macOS BSD vs GNU sed differences.
_sed_inplace() {
  local pattern="$1"
  local file="$2"
  if [[ "$(uname)" == "Darwin" ]]; then
    sed -i '' -E "$pattern" "$file"
  else
    sed -i -E "$pattern" "$file"
  fi
}

# 1. Cargo.toml — package name (kebab-case allowed) + lib/bin names
#    (underscored crate name).
_sed_inplace "s/^name = \"${OLD_NAME}\"$/name = \"${NEW_NAME}\"/g" Cargo.toml
_sed_inplace "s/^name = \"${OLD_NAME}\"$/name = \"${CRATE_NAME}\"/g" Cargo.toml

# 2. Other top-level files — both forms, with word boundaries.
TOP_TARGETS=(
  README.md
  CHANGELOG.md
  CONTRIBUTING.md
  CODE_OF_CONDUCT.md
  SECURITY.md
  book.toml
  rust-toolchain.toml
)
for f in "${TOP_TARGETS[@]}"; do
  [[ -f "$f" ]] || continue
  _sed_inplace "s/\b${OLD_NAME}\b/${CRATE_NAME}/g" "$f"
done

# 3. Source/test/bench/doc trees.
find src tests benches docs -type f \
    \( -name '*.rs' -o -name '*.md' -o -name '*.toml' \) -print0 \
  | while IFS= read -r -d '' f; do
      _sed_inplace "s/\b${OLD_NAME}\b/${CRATE_NAME}/g" "$f"
    done

cat <<EOF

Renamed:
  package name → ${NEW_NAME}     (Cargo.toml [package].name)
  crate name   → ${CRATE_NAME}   (use ${CRATE_NAME}::...)

Next steps:
  1. Review the diff:    git diff
  2. Build + test:       cargo build && cargo test
  3. Delete this script: rm rename.sh && git add -A && git commit -m "chore: rename project to ${NEW_NAME}"

EOF
