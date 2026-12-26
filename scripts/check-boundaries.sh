#!/usr/bin/env bash
# What may depend on what, and what may not be said where (AGENTS.md).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
failed=0
fail() {
  echo "Boundary violation: $*"
  failed=1
}

# The shared crates know no world: not its words, not its toolkit, not a
# model's name.
names='harbou?r|lighthouse|resident|gpui|pi_agent|openai|anthropic|llm'
for crate in world-core world-persistence world-paint; do
  if found=$(grep -RniE --include='*.rs' -- "$names" "crates/$crate/src"); then
    fail "$crate names what it should not know:"
    echo "$found"
  fi
done

# Each part links only what is listed for it, however indirectly.
links() {
  local crate="$1" allowed="$2" linked
  linked=$(cargo tree --offline --locked -q -p "$crate" -e normal --prefix none \
    | awk '{print $1}' | sort -u)
  for name in $linked; do
    [[ "$name" == "$crate" || " $allowed " == *" $name "* ]] && continue
    fail "$crate links $name"
  done
}
links world-core ""
links harbour "world-core"
links world-sound ""
for crate in world-persistence world-paint harbour-art harbour-web; do
  if cargo tree --offline --locked -q -p "$crate" -e normal --prefix none | grep -qE '^(gpui|cpal) '; then
    fail "$crate links the window's toolkit"
  fi
done

# No `unsafe` code. Every crate root forbids it, but for two libraries that
# deny it: the app's one libc call is in `allocator.rs`, and the web page is
# handed memory in `door.rs`.
crate_roots=$(cargo metadata --no-deps --format-version 1 --offline \
  | python3 -c '
import json, sys
for package in json.load(sys.stdin)["packages"]:
    for target in package["targets"]:
        if set(target["kind"]) & {"lib", "rlib", "bin", "proc-macro", "cdylib"}:
            print(target["src_path"])
')
[[ -n "$crate_roots" ]] || fail "cargo metadata lists no crate"
while IFS= read -r crate_root; do
  relative="${crate_root#"$ROOT"/}"
  wanted="#![forbid(unsafe_code)]"
  [[ "$relative" =~ ^apps/(world-machine-desktop|harbour-web)/src/lib.rs$ ]] && wanted="#![deny(unsafe_code)]"
  grep -qF -- "$wanted" "$crate_root" || fail "$relative does not say $wanted"
done <<< "$crate_roots"

[[ "$failed" -eq 0 ]] || exit 1
echo "Architecture boundary check passed."
