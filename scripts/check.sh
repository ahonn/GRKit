#!/bin/sh
# Runs the checks of the Tests workflow on this computer. CI calls the same
# modes, so a check that passes here passes there with the same toolchain.
#
#   scripts/check.sh           Rust and web checks. It adds the ARM builds when
#                              GRKIT_CLANG and GRKIT_LLD name the release
#                              toolchain, and the firmware tests when the six
#                              firmware variables below are also set.
#   scripts/check.sh stack     ARM stack budgets of Date Imprint (GRKIT_CLANG, GRKIT_LLD).
#   scripts/check.sh sanitize  Native tests with AddressSanitizer and UBSan
#                              (GRKIT_SANITIZER_CC, default clang).
#   scripts/check.sh fastboot  Fast-boot firmware code (GRKIT_CLANG, GRKIT_LLD).
#
# Firmware tests read the official firmware files from GRKIT_TEST_FIRMWARE
# (GR III 2.10), GRKIT_TEST_FIRMWARE_GR3_221, GRKIT_TEST_FIRMWARE_GR4 (GR IV
# 1.11), GRKIT_TEST_FIRMWARE_GR4_120, GRKIT_TEST_FIRMWARE_GR4_120_0528, and
# GRKIT_TEST_FIRMWARE_GR4_121. GRKIT_TEST_RTOS_GR4_111_20260218, an RTOS
# capture of GR IV 1.11, adds to the relocation test. Other firmware tests name
# their own variable in their source and skip without it.
set -eu
cd "$(dirname "$0")/.."

step() { printf '\n== %s\n' "$*"; }

need_arm() {
    if [ -z "${GRKIT_CLANG:-}" ] || [ -z "${GRKIT_LLD:-}" ]; then
        echo "Set GRKIT_CLANG and GRKIT_LLD to the release toolchain." >&2
        exit 2
    fi
}

stack() {
    need_arm
    for name in tests::modules::date_blur_stays_within_stack_budget \
        tests::modules::date_chain_stays_within_stack_budget; do
        step "Stack budget: $name"
        # A renamed test would otherwise pass as zero tests.
        cargo test -p grkit-build --locked --lib -- --ignored --exact "$name" --list |
            grep -Fx "$name: test"
        cargo test -p grkit-build --locked --lib -- --ignored --exact "$name"
    done
}

sanitize() {
    cc="$(pwd)/.github/scripts/clang-sanitized.sh"
    export GRKIT_HOST_CC="$cc"
    export UBSAN_OPTIONS="${UBSAN_OPTIONS:-halt_on_error=1:print_stacktrace=1}"
    for module in glow date grain; do
        step "Sanitized module test: $module"
        cargo run --locked -p grkit-cli -- module test --dir "modules/$module" --cc "$cc"
    done
    step "Sanitized native contracts"
    cargo test --locked -p grkit-core --test native_contracts
}

fastboot() {
    need_arm
    step "Fast-boot firmware code"
    cargo test -p grkit-firmware --locked -- --ignored fastboot_code_
}

case "${1:-all}" in
    stack) stack; exit ;;
    sanitize) sanitize; exit ;;
    fastboot) fastboot; exit ;;
    all) ;;
    *)
        echo "usage: scripts/check.sh [stack | sanitize | fastboot]" >&2
        exit 2
        ;;
esac

step Rust format
cargo fmt --all -- --check
step Clippy
cargo clippy --workspace --all-targets --locked -- -D warnings
step Rust and host C tests
GRKIT_REQUIRE_NATIVE_TESTS=1 cargo test --workspace --locked
step WebAssembly build
cargo build -p grkit-wasm --target wasm32-unknown-unknown --release --locked
step Change files
sh .github/scripts/check-changesets.sh

if [ -n "${GRKIT_CLANG:-}" ] && [ -n "${GRKIT_LLD:-}" ]; then
    step ARM builds
    cargo test -p grkit-build --locked -- --ignored synthetic_ dump_
    if [ -n "${GRKIT_TEST_FIRMWARE:-}" ] && [ -n "${GRKIT_TEST_FIRMWARE_GR3_221:-}" ] &&
        [ -n "${GRKIT_TEST_FIRMWARE_GR4:-}" ] &&
        [ -n "${GRKIT_TEST_FIRMWARE_GR4_120:-}" ] && [ -n "${GRKIT_TEST_FIRMWARE_GR4_120_0528:-}" ] &&
        [ -n "${GRKIT_TEST_FIRMWARE_GR4_121:-}" ]; then
        step Firmware tests
        cargo test -p grkit-build --locked --release -- --ignored
    else
        step "Firmware tests skipped: set the six GRKIT_TEST_FIRMWARE variables"
    fi
else
    step "ARM builds skipped: set GRKIT_CLANG and GRKIT_LLD"
fi

step Web
cd web
pnpm install --frozen-lockfile
pnpm wasm
pnpm typecheck
pnpm test
