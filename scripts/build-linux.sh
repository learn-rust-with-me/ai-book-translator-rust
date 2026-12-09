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
test -s "$stage/third-party-notices/webpki-roots-1.0.12/CDLA-Permissive-2.0.txt"
cp deploy/linux/ai-book-translator.service "$stage/"
printf 'portable\n' > "$stage/portable.marker"
artifact="dist/AI-Book-Translator-0.9.5-linux-$kind-$(uname -m).tar.gz"
[[ ! -e "$artifact" ]] || { echo 'Artifact already exists.' >&2; exit 1; }
tar -czf "$artifact" -C "$stage" .
sha256sum "$artifact" > "$artifact.sha256"
cat "$artifact.sha256"
