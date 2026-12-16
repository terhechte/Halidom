#!/bin/sh
# Package the existing debug builds after cargo build and tools/web.sh.
set -eu
cd "$(dirname "$0")/.."
dest="$PWD/target/downloads"
mkdir -p "$dest"
work="$(mktemp -d "$PWD/target/bundle.XXXXXX")"
mkdir -p "$work/Halidom"
cp target/debug/halidom tools/play-linux.sh README.md "$work/Halidom"
cp -R assets "$work/Halidom/"
mkdir -p "$work/Halidom/docs" target/site/docs
cp docs/Bevy-MIT.txt "$work/Halidom/docs/"
cp docs/Bevy-MIT.txt target/site/docs/
(cd "$work" && zip -q -r -1 "$work/linux.zip" Halidom)
(cd target/site && zip -q -r -1 "$work/web.zip" index.html halidom.js halidom_bg.wasm assets docs/Bevy-MIT.txt)
zip -q -r -1 "$work/source.zip" Cargo.toml Cargo.lock src tools README.md docs assets .gitignore index.html -x "*__pycache__*"
for name in linux web source; do
    unzip -tq "$work/$name.zip"
    mv "$work/$name.zip" "$dest/Halidom-$name.zip"
done
