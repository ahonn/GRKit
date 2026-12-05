#!/bin/sh
# Checks the change files in .changeset/ before Release PR reads them.
#
# Each file starts with a front matter that names one package (default or
# app) with one bump (patch, minor, or major), and then gives the text for the
# changelog.
set -eu
cd "$(dirname "$0")/../.."

failed=0
fail() {
    echo "::error file=$1::$2"
    failed=1
}

for file in .changeset/*.md; do
    [ -e "$file" ] || continue
    if [ "$(sed -n 1p "$file")" != "---" ]; then
        fail "$file" "A change file starts with a front matter line '---'."
        continue
    fi
    end=$(awk 'NR > 1 && $0 == "---" { print NR; exit }' "$file")
    if [ -z "$end" ]; then
        fail "$file" "The front matter has no closing line '---'."
        continue
    fi
    entries=$(sed -n "2,$((end - 1))p" "$file" | grep -v '^[[:space:]]*$' || true)
    count=$(printf '%s\n' "$entries" | grep -c . || true)
    if [ "$count" -ne 1 ]; then
        fail "$file" "A change file names one package, not $count."
        continue
    fi
    entry=$(printf '%s' "$entries" | tr -d " \"'")
    case "$entry" in
        default:patch | default:minor | default:major | app:patch | app:minor | app:major) ;;
        *) fail "$file" "Write 'default' or 'app', then 'patch', 'minor', or 'major', not '$entries'." ;;
    esac
    if ! sed -n "$((end + 1)),\$p" "$file" | grep -q '[^[:space:]]'; then
        fail "$file" "The change file has no text for the changelog."
    fi
done
exit "$failed"
