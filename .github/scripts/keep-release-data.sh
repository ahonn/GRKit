#!/bin/sh
# Gives the site the release data of VERSION in a folder of its own,
# v/VERSION/, next to the data of the newest other releases on the site branch.
# A page reads only the data of the release that it was built with
# (web/src/catalog.ts, dataUrl): the packager of a release accepts only the
# runtimes of that release, and a browser can keep a page of an earlier release
# open, or show it again from its cache, after a deploy.
# The root folders stay the data of VERSION, for the app and for the pages of
# the releases before v/.
# TREE is the site to commit, with the data of VERSION in its root folders.
# BRANCH is a checkout of the site branch.
# Usage: sh keep-release-data.sh TREE BRANCH VERSION
set -eu

# The releases that the site keeps data for, VERSION included.
KEEP=3

if [ "$#" -ne 3 ]; then
  echo "Usage: $0 TREE BRANCH VERSION" >&2
  exit 2
fi
tree=$1
branch=$2
version=$3
case $version in
  '' | *[!0-9.]*)
    echo "Expected a version such as 1.7.2, not $version." >&2
    exit 2
    ;;
esac
if [ -e "$tree/v" ]; then
  echo "$tree already has v/." >&2
  exit 1
fi

own="$tree/v/$version"
mkdir -p "$own"
# Releases before 1.3.0 have no modules/.
for data in runtime effects guides modules; do
  if [ -d "$tree/$data" ]; then
    cp -R "$tree/$data" "$own/"
  fi
done
# The signed statement of each camera. The other files of release/ are the
# app's, which reads them from the root.
for statement in "$tree"/release/*/RELEASE.JSON; do
  camera_dir=$(dirname "$statement")
  if [ -f "$statement" ] && [ -f "$camera_dir/RELEASE.SIG" ]; then
    mkdir -p "$own/release/${camera_dir##*/}"
    cp "$statement" "$camera_dir/RELEASE.SIG" "$own/release/${camera_dir##*/}/"
  fi
done

if [ -d "$branch/v" ]; then
  for other in $(ls "$branch/v" | grep -vxF "$version" \
    | sort -t . -k 1,1nr -k 2,2nr -k 3,3nr | head -n $((KEEP - 1))); do
    cp -R "$branch/v/$other" "$tree/v/"
  done
fi
echo "The site keeps the data of $(ls "$tree/v" | tr '\n' ' ')"
