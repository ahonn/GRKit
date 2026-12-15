#!/bin/sh
# Puts APK on the prerelease app-latest as GRKit.apk, with its SHA-256. The
# site's /app/GRKit.apk sends to that file when it cannot find the newest
# app-v<version> release (web/src/edge.ts). The release is made again if it is
# gone.
# Needs GH_TOKEN with contents: write, and GITHUB_REPOSITORY.
# Usage: sh app-latest.sh APK
set -eu

apk=$1
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp "$apk" "$dir/GRKit.apk"
(cd "$dir" && shasum -a 256 GRKit.apk > GRKit.apk.sha256)

if ! gh release view app-latest --repo "$GITHUB_REPOSITORY" > /dev/null 2>&1; then
  gh release create app-latest --repo "$GITHUB_REPOSITORY" --prerelease --latest=false \
    --title "GRKit app for Android, newest" \
    --notes "The newest APK of the GRKit phone app. The release of each version is app-v<version>."
fi
gh release upload app-latest --repo "$GITHUB_REPOSITORY" \
  "$dir/GRKit.apk" "$dir/GRKit.apk.sha256" --clobber
