#!/usr/bin/env bash
# Installs or updates Tegami on Linux, for this user only, into ~/.local (or PREFIX): the
# app, its WPE WebKit, the desktop entry and icons. No root.
#
#   curl -fsSL https://raw.githubusercontent.com/thoriqadillah/tegami-desktop/main/install.sh | bash
#
# TEGAMI_VERSION=v0.1.0 picks a release (default: the newest). The app's Update runs this
# same script (src/update_linux.rs), then a restart opens the new version.
set -euo pipefail

REPO="thoriqadillah/tegami-desktop"
arch="$(uname -m)"
if [ "$arch" != x86_64 ]; then
  echo "Tegami is only built for x86_64 Linux so far (this is $arch)." >&2
  exit 1
fi
for tool in curl tar sha256sum; do
  command -v "$tool" >/dev/null || { echo "Tegami's installer needs $tool." >&2; exit 1; }
done

tag="${TEGAMI_VERSION:-}"
if [ -z "$tag" ]; then
  tag="$(curl -fsSL -H 'Accept: application/vnd.github+json' \
    "https://api.github.com/repos/$REPO/releases/latest" 2>/dev/null \
    | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -1)" || true
fi
[ -n "$tag" ] || {
  echo "Couldn't find a published Tegami release (https://github.com/$REPO/releases)." >&2
  echo "If one is being built, try again once it's published." >&2
  exit 1
}

name="Tegami-$tag-linux-$arch.tar.gz"
base="https://github.com/$REPO/releases/download/$tag"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# The download's progress bar goes to a terminal, or to the app's Update (TEGAMI_PROGRESS),
# which reads how far it has got (src/update_linux.rs).
bar=--silent
if [ -t 2 ] || [ -n "${TEGAMI_PROGRESS:-}" ]; then bar=--progress-bar; fi
echo "Downloading Tegami $tag…"
curl -fSL "$bar" -o "$work/$name" "$base/$name"
curl -fsSL -o "$work/SHA256SUMS.txt" "$base/SHA256SUMS.txt"
# Only a tarball matching the release's checksum is installed.
(cd "$work" && grep "  $name\$" SHA256SUMS.txt | sha256sum -c --quiet -) || {
  echo "The download doesn't match the release's checksum: not installed." >&2
  exit 1
}

mkdir "$work/unpacked"
tar -xzf "$work/$name" -C "$work/unpacked"
inner="$(find "$work/unpacked" -maxdepth 2 -name install.sh -print -quit)"
[ -n "$inner" ] || { echo "The tarball has no install.sh." >&2; exit 1; }
bash "$inner"
