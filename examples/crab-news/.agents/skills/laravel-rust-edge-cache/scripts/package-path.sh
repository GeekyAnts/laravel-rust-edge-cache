#!/usr/bin/env sh
# Prints the directory of the laravel-rust-edge-cache version this application resolves, so you can
# read its README.md, js/inertia.ts, and source for the exact installed version.
set -eu

host=$(rustc -vV | awk '/^host:/ { print $2 }')

meta=$(cargo metadata --format-version 1 --offline --filter-platform "$host" 2>/dev/null || cargo metadata --format-version 1 --filter-platform "$host")

printf '%s' "$meta" | python3 -c '
import json, os, sys
meta = json.load(sys.stdin)
for pkg in meta["packages"]:
    if pkg["name"] == "laravel-rust-edge-cache":
        print(os.path.dirname(pkg["manifest_path"]))
        sys.exit(0)
sys.exit("laravel-rust-edge-cache is not a dependency of this application")
'
