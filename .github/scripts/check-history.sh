#!/bin/sh
# Checks that effects/history.json only grows. The Wi-Fi service upgrades an
# official Look on the card only when its body is in this list, so a removed
# body leaves the cameras that have it on the old Look.
#
# Usage: check-history.sh <base commit>. Without a base, or for a base that
# has no history file, there is nothing to compare.
set -eu
cd "$(dirname "$0")/../.."

base=${1:-}
case "$base" in '' | 0000000000000000000000000000000000000000) exit 0 ;; esac
git cat-file -e "$base:effects/history.json" 2>/dev/null || exit 0

git show "$base:effects/history.json" | python3 -c '
import json, sys
old = json.load(sys.stdin)
new = json.load(open("effects/history.json"))
lost = [f"{look} {body}" for look, bodies in old.items()
        for body in bodies if body not in new.get(look, [])]
for entry in lost:
    print(f"::error file=effects/history.json::The history lost {entry}.")
sys.exit(1 if lost else 0)
'
