#!/usr/bin/env bash
# Put the Linux build and the files it needs beside it into one archive:
#   bash scripts/package-linux.sh        ->  houdini-bridge-mcp-linux-x86_64.tar.gz
# Run it after `cargo build --release`. CI and the release workflow both use it.
set -euo pipefail
cd "$(dirname "$0")/.."
name=houdini-bridge-mcp-linux-x86_64
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/$name/scripts"
cp "${CARGO_TARGET_DIR:-gateway/target}/release/houdini-bridge-mcp" "$stage/$name/"
cp scripts/harden-firewall.sh "$stage/$name/scripts/"
cp -R houdini_package houdini_executor downloader reference data \
      README.md LICENSE COMMERCIAL-LICENSE.md THIRD-PARTY-LICENSES.md "$stage/$name/"
find "$stage" -name __pycache__ -type d -prune -exec rm -rf {} +
chmod 755 "$stage/$name/houdini-bridge-mcp" "$stage/$name/scripts/harden-firewall.sh"
tar -C "$stage" --owner=0 --group=0 -czf "$name.tar.gz" "$name"
echo "$name.tar.gz: $(wc -c < "$name.tar.gz") bytes"
