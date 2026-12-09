#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
bootstrap=0
headless=0
format=0
for arg in "$@"; do
  case "$arg" in
    --bootstrap-lock) bootstrap=1 ;;
    --headless) headless=1 ;;
    --format) format=1 ;;
    *) echo "Unknown argument: $arg" >&2; exit 2 ;;
  esac
done
# Verify the exact reviewed CA data agreement before building or packaging.
notice='third-party-notices/webpki-roots-1.0.12/CDLA-Permissive-2.0.txt'
expected_notice='e271993808fec50ab29350b39539cdec611a9103f827e0aa26d61da70e2d33f8'
verify_notice() {
  [[ -f "$1" && ! -L "$1" ]] || { echo 'Missing or unsafe CA data notice' >&2; exit 1; }
  printf '%s  %s\n' "$expected_notice" "$1" | sha256sum --check --status || { echo 'CA data notice checksum mismatch' >&2; exit 1; }
}
verify_notice "$notice"
if [[ ! -f Cargo.lock ]]; then
  if (( ! bootstrap )); then echo 'Missing Cargo.lock. Run with --bootstrap-lock once and review/retain it.' >&2; exit 1; fi
  cargo generate-lockfile
fi
if (( format )); then cargo fmt --all; fi
cargo fmt --all -- --check
packages=(--workspace)
kind=desktop
if (( headless )); then packages=(-p ai-book-translator); kind=headless; fi
cargo check "${packages[@]}" --locked
cargo test "${packages[@]}" --locked
cargo build "${packages[@]}" --release --locked
stage="dist/linux-$kind-staging"
if [[ -e "$stage" ]]; then echo "Move old $stage first." >&2; exit 1; fi
mkdir -p "$stage"
install -m 0755 target/release/ai-book-translator "$stage/"
if (( ! headless )); then install -m 0755 target/release/translator-desktop "$stage/"; fi
cp README.md DEPLOYMENT.md SECURITY.md "$stage/"
# Carry the exact CA data license alongside both development artifact types.
cp -R third-party-notices "$stage/"
verify_notice "$stage/$notice"
# Carry original notices for all six committed path-vendored packages.
vendor_notices=(
  'cosmic-text-font-probe/LICENSE-APACHE'
  'cosmic-text-font-probe/LICENSE-MIT'
  'cryoglyph/LICENSE-APACHE'
  'cryoglyph/LICENSE-MIT'
  'cryoglyph/LICENSE-ZLIB'
  'fontdb-ttc-probe/LICENSE'
  'fontdb-ttc-probe/TTF-PARSER-LICENSE-MIT'
  'fontdb-ttc-probe/TTF-PARSER-LICENSE-APACHE'
  'gpu-allocator/LICENSE-APACHE'
  'gpu-allocator/LICENSE-MIT'
  'iced_winit-font-probe/LICENSE'
  'mundy/license.txt'
)
for rel in "${vendor_notices[@]}"; do
  [[ -f "vendor/$rel" && ! -L "vendor/$rel" ]] || { echo 'Missing or unsafe vendor notice' >&2; exit 1; }
  install -D -m 0644 "vendor/$rel" "$stage/third-party-notices/vendor/$rel"
  cmp "vendor/$rel" "$stage/third-party-notices/vendor/$rel"
done
cp deploy/linux/ai-book-translator.service "$stage/"
printf 'portable\n' > "$stage/portable.marker"
artifact="dist/AI-Book-Translator-0.9.5-linux-$kind-$(uname -m).tar.gz"
[[ ! -e "$artifact" ]] || { echo 'Artifact already exists.' >&2; exit 1; }
tar -czf "$artifact" -C "$stage" .
sha256sum "$artifact" > "$artifact.sha256"
cat "$artifact.sha256"
