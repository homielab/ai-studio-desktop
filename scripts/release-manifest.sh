#!/usr/bin/env bash
# Used by the release workflow.
#
#   release-manifest.sh <version> <dir> <download-url>
#     Prints the updater's latest.json for the release files in <dir>
#     (named as the workflow names them, each with its .sig next to it).
#   release-manifest.sh --notes <version>
#     Prints the version's section of CHANGELOG.md.
set -euo pipefail

cd "$(dirname "$0")/.."

notes() {
  local text
  text="$(awk -v version="$1" '
    /^## \[/ { found = index($0, "## [" version "]") == 1; next }
    found
  ' CHANGELOG.md | sed -e '/./,$!d')"
  if [ -n "$text" ]; then
    printf '%s\n' "$text"
  else
    echo "See CHANGELOG.md for what changed."
  fi
}

if [ "${1:-}" = "--notes" ]; then
  notes "${2:?version}"
  exit
fi

version="${1:?version}"
dir="${2:?directory with the release files}"
url="${3:?download url}"

mac="ai-studio-desktop-$version-mac-arm64.app.tar.gz"
windows="ai-studio-desktop-setup-$version.exe"
for file in "$mac" "$mac.sig" "$windows" "$windows.sig"; do
  [ -s "$dir/$file" ] || { echo "missing $dir/$file" >&2; exit 1; }
done

jq -n \
  --arg version "$version" \
  --arg notes "$(notes "$version")" \
  --arg pub_date "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
  --arg mac_url "$url/$mac" \
  --arg mac_signature "$(cat "$dir/$mac.sig")" \
  --arg windows_url "$url/$windows" \
  --arg windows_signature "$(cat "$dir/$windows.sig")" \
  '{
    version: $version,
    notes: $notes,
    pub_date: $pub_date,
    platforms: {
      "darwin-aarch64": { signature: $mac_signature, url: $mac_url },
      "windows-x86_64": { signature: $windows_signature, url: $windows_url }
    }
  }'
