#!/bin/sh
# Builds the browser version into target/web. It only builds: nothing is started or
# opened. Needs `rustup target add wasm32-unknown-unknown` once.
set -e
cd "$(dirname "$0")/.."

cargo build --release --locked --target wasm32-unknown-unknown

# The script of macroquad has to be of the same version as the library.
library=$(cargo metadata --format-version 1 --locked --filter-platform wasm32-unknown-unknown |
    python3 -c 'import json, sys
print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "macroquad"))')

mkdir -p target/web
cp web/index.html web/page.js target/web/
cp "$(dirname "$library")/js/mq_js_bundle.js" target/web/macroquad.js
cp target/wasm32-unknown-unknown/release/kb2remake.wasm target/web/

# A browser keeps old files for a while. With their contents in the addresses it never
# mixes the files of two versions.
python3 - target/web <<'END'
import hashlib, pathlib, sys
folder = pathlib.Path(sys.argv[1])
page = (folder / "index.html").read_text()
for name in ("macroquad.js", "page.js", "kb2remake.wasm"):
    mark = hashlib.sha256((folder / name).read_bytes()).hexdigest()[:12]
    assert f'"{name}"' in page, name
    page = page.replace(f'"{name}"', f'"{name}?v={mark}"')
(folder / "index.html").write_text(page)
END
ls -l target/web
