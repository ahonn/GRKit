#!/bin/sh
# Builds WPASUP, the program that joins a Wi-Fi network for the Wireless Transfer
# module (crates/grkit-wireless): wpa_supplicant with libnl, as one static
# program for the camera's Linux. Writes DIR/WPASUP, and DIR/source with all
# that a person needs to build it again: both source archives, whose licenses
# need this for libnl, and this script.
# Each download must match its pinned SHA-256.
# Usage: sh .github/scripts/build-supplicant.sh DIR
set -eu

if [ "$#" -ne 1 ]; then
  echo "Usage: $0 DIR" >&2
  exit 2
fi
mkdir -p "$1/source"
out=$(cd "$1" && pwd)
script=$(cd "$(dirname "$0")" && pwd)/$(basename "$0")

wpa=wpa_supplicant-2.11
wpa_sha256=912ea06f74e30a8e36fbb68064d6cdff218d8d591db0fc5d75dee6c81ac7fc0a
nl=libnl-3.11.0
nl_sha256=2a56e1edefa3e68a7c00879496736fdbf62fc94ed3232c0baba127ecfa76874d
# Zig is a C compiler with the musl library for the camera.
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64)
    zig=ziglang-0.15.2-py3-none-manylinux_2_12_x86_64.manylinux2010_x86_64.musllinux_1_1_x86_64.whl
    zig_sha256=806316453d1ede7174ed3fefb8e5348154629089c3bb5fe812dfd0e172fac130
    ;;
  Darwin-arm64)
    zig=ziglang-0.15.2-py3-none-macosx_12_0_arm64.whl
    zig_sha256=acae2a9ce67ed249ad68d42c21bc73b5f9d51a33ba5ea42f609f78683e8d9bb7
    ;;
  *)
    echo "No pinned Zig build for $(uname -s) $(uname -m)." >&2
    exit 1
    ;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# fetch URL FILE SHA256: downloads URL to FILE and checks its SHA-256.
fetch() {
  curl --fail --location --silent --show-error --retry 3 -o "$2" "$1"
  if command -v shasum >/dev/null; then
    actual=$(shasum -a 256 "$2")
  else
    actual=$(sha256sum "$2")
  fi
  if [ "${actual%% *}" != "$3" ]; then
    echo "The SHA-256 of $1 differs from the pinned value." >&2
    exit 1
  fi
}

# step NAME COMMAND...: runs COMMAND, and shows its output only if it fails.
step() {
  name=$1
  shift
  if ! "$@" >"$work/$name.log" 2>&1; then
    tail -n 40 "$work/$name.log" >&2
    echo "$name failed." >&2
    exit 1
  fi
}

fetch "https://w1.fi/releases/$wpa.tar.gz" "$out/source/$wpa.tar.gz" "$wpa_sha256"
fetch "https://github.com/thom311/libnl/releases/download/libnl3_11_0/$nl.tar.gz" \
  "$out/source/$nl.tar.gz" "$nl_sha256"
fetch "https://files.pythonhosted.org/packages/py3/z/ziglang/$zig" "$work/zig.zip" "$zig_sha256"
cp "$script" "$out/source/"
mkdir "$work/zig" "$work/bin"
unzip -q "$work/zig.zip" -d "$work/zig"
tar -xzf "$out/source/$wpa.tar.gz" -C "$work"
tar -xzf "$out/source/$nl.tar.gz" -C "$work"

zig=$work/zig/ziglang/zig
chmod +x "$zig"
export ZIG_GLOBAL_CACHE_DIR="$work/cache" ZIG_LOCAL_CACHE_DIR="$work/cache"
for tool in ar ranlib; do
  printf '#!/bin/sh\nexec "%s" %s "$@"\n' "$zig" "$tool" >"$work/bin/$tool"
done
printf '#!/bin/sh\nexec "%s" cc -target arm-linux-musleabi -mcpu=cortex_a7 "$@"\n' "$zig" >"$work/bin/cc"
chmod +x "$work/bin/cc" "$work/bin/ar" "$work/bin/ranlib"
export CC="$work/bin/cc" AR="$work/bin/ar" RANLIB="$work/bin/ranlib"
jobs=$(getconf _NPROCESSORS_ONLN)

cd "$work/$nl"
step configure-libnl ./configure --host=arm-linux-musleabi --disable-shared --enable-static \
  --disable-cli --disable-debug CFLAGS=-Os
step build-libnl make -j"$jobs" lib/libnl-3.la lib/libnl-genl-3.la

cd "$work/$wpa/wpa_supplicant"
cat >.config <<'CONFIG'
CONFIG_DRIVER_NL80211=y
CONFIG_LIBNL32=y
CONFIG_CTRL_IFACE=y
CONFIG_BACKEND=file
CONFIG_TLS=internal
CONFIG_CRYPTO=internal
CONFIG_INTERNAL_LIBTOMMATH=y
CONFIG_OS=unix
CONFIG_L2_PACKET=linux
CONFIG_NO_CONFIG_BLOBS=y
CONFIG_NO_RANDOM_POOL=y
CONFIG_NO_ACCOUNTING=y
CONFIG_DEBUG_FILE=y
CONFIG
export CFLAGS="-Os -MMD -Wall -I$work/$nl/include" \
  LDFLAGS="-static -s -L$work/$nl/lib/.libs" PKG_CONFIG=false
step build-wpa-supplicant make -j"$jobs" wpa_supplicant
cp wpa_supplicant "$out/WPASUP"
