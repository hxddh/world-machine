#!/usr/bin/env bash
# Builds the web page: a folder of files that needs no server of its own.
#   apps/harbour-web/build.sh [FOLDER]     (target/site if none is given)
# Needs the wasm32-unknown-unknown target, and Python with fonttools and
# brotli for the typefaces.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="${1:-$ROOT/target/site}"
cd "$ROOT"
cargo build --locked --profile web --target wasm32-unknown-unknown -p harbour-web
built="${CARGO_TARGET_DIR:-$ROOT/target}/wasm32-unknown-unknown/web/harbour_web.wasm"

mkdir -p "$OUT/fonts"
cp apps/harbour-web/site/* "$OUT/"
cat LICENSE apps/world-machine-desktop/acknowledgements.tsv \
    apps/world-machine-desktop/fonts/OFL.txt > "$OUT/licences.txt"
python3 - "$built" "$OUT" <<'PY'
"""The code and the letters of moving pictures are kept in scripts, so that
the page also opens from a folder, where a page may not read files."""
import base64
import sys
from pathlib import Path

from fontTools.ttLib import TTFont

code, out = Path(sys.argv[1]), Path(sys.argv[2])


def script(name: str, constant: str, content: bytes) -> None:
    words = base64.b64encode(content).decode()
    (out / name).write_text(f'var {constant}="{words}";\n')


script("wasm.js", "HARBOUR_WASM", code.read_bytes())
for language, family in {"zh": "WorldTextSC", "en": "WorldText", "ja": "WorldTextJA"}.items():
    face = Path("apps/world-machine-desktop/fonts") / f"{family}-400.ttf"
    script(f"fonts/{language}.js", "HARBOUR_LETTERS", face.read_bytes())
    small = TTFont(face)
    small.flavor = "woff2"
    small.save(out / "fonts" / f"{language}.woff2")
PY
# The page that is kept for later is known by what is in it.
build="$(cd "$OUT" && find . -type f ! -name sw.js | LC_ALL=C sort | xargs sha256sum | sha256sum | cut -c1-16)"
sed -i.was "s/'BUILD'/'$build'/" "$OUT/sw.js" && rm "$OUT/sw.js.was"
du -sh "$OUT"
