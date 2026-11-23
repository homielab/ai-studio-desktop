#!/usr/bin/env bash
# Used by the release workflow.
#
#   electron-update-files.sh mac <version> <dir>      > latest-mac.yml
#   electron-update-files.sh windows <version> <dir>  > latest.yml
#
# Prints the update file that the Electron versions of the app (1.5.x and
# older, electron-updater) read from the latest GitHub release, pointing at
# this version's installer in <dir> (named as the workflow names it). This is
# how those installs move to the current app. The app's own updater uses
# latest.json (release-manifest.sh) instead.
set -euo pipefail

platform="${1:?mac or windows}"
version="${2:?version}"
dir="${3:?directory with the release files}"

case "$platform" in
  # electron-updater on an Apple Silicon Mac only takes a .zip with "arm64" in its name.
  mac) file="ai-studio-desktop-$version-mac-arm64.zip" ;;
  windows) file="ai-studio-desktop-setup-$version.exe" ;;
  *) echo "unknown platform: $platform (mac or windows)" >&2; exit 1 ;;
esac
[ -s "$dir/$file" ] || { echo "missing $dir/$file" >&2; exit 1; }

sha512="$(openssl dgst -sha512 -binary "$dir/$file" | openssl base64 -A)"
size="$(wc -c < "$dir/$file" | tr -d '[:space:]')"

cat <<EOF
version: $version
files:
  - url: $file
    sha512: $sha512
    size: $size
path: $file
sha512: $sha512
releaseDate: '$(date -u +%Y-%m-%dT%H:%M:%S.000Z)'
EOF
