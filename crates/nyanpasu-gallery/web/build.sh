#!/usr/bin/env bash
# Builds the gallery as a web page into `target/gallery`, or the directory
# given. Needs the wasm32-unknown-unknown target, uv, the Noto Sans CJK fonts
# and wasm-bindgen of the version in Cargo.lock.
set -euo pipefail

cd "$(dirname "$0")/.."
root=$(cd ../.. && pwd)
target=${CARGO_TARGET_DIR:-$root/target}
out=${1:-$target/gallery}
fonts=$target/gallery-fonts

# A browser has no fonts for the program. Embed the glyphs the pages use.
rm -rf "$fonts"
mkdir -p "$fonts"
text=$(mktemp)
trap 'rm -f "$text"' EXIT
find ui -name '*.slint' -exec cat {} + >"$text"
subset() { # <file> <fontconfig pattern>
  local family=${2%%:*} name source index
  IFS='|' read -r name source index < <(fc-match -f '%{family}|%{file}|%{index}\n' "$2")
  if [[ $name != *"$family"* ]]; then
    echo "$family is not installed" >&2
    exit 1
  fi
  uvx --from fonttools==4.60.1 pyftsubset "$source" --font-number="$index" \
    --text-file="$text" --unicodes=U+20-7E --output-file="$fonts/$1.otf"
}
subset sans-regular 'Noto Sans CJK SC:regular'
subset sans-bold 'Noto Sans CJK SC:bold'
subset mono-regular 'Noto Sans Mono CJK SC:regular'

NYANPASU_GALLERY_FONTS=$fonts cargo build --locked --package nyanpasu-gallery \
  --target wasm32-unknown-unknown --profile web

rm -rf "$out"
mkdir -p "$out"
wasm-bindgen --target web --no-typescript --remove-name-section \
  --remove-producers-section --out-dir "$out" \
  "$target/wasm32-unknown-unknown/web/nyanpasu-gallery.wasm"
version=$(cat "$out"/* | sha256sum | cut -c1-12)
sed "s/VERSION/$version/g" web/index.html >"$out/index.html"
ls -l "$out"
