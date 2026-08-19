#!/usr/bin/env sh
#
# brolang installer — a sigma-certified installation procedure.
#
# Downloads a prebuilt binary from GitHub Releases, and falls back to
# `cargo install --path .` when no prebuilt matches your platform.
#
# usage:
#   curl -fsSL https://raw.githubusercontent.com/PrathamGhaywat/brolang/main/scripts/install.sh | sh
#   BROLANG_INSTALL_DIR="$HOME/.local/bin" sh scripts/install.sh
#
set -eu

REPO="PrathamGhaywat/brolang"
BASE_URL="https://github.com/${REPO}/releases/latest/download"
INSTALL_DIR="${BROLANG_INSTALL_DIR:-}"

say() { printf '%s\n' "$*"; }
die() { say "ERROR: $*" >&2; exit 1; }

if command -v curl >/dev/null 2>&1; then
    download() { curl -fsSL "$1" -o "$2"; }
elif command -v wget >/dev/null 2>&1; then
    download() { wget -q "$1" -O "$2"; }
else
    die "need curl or wget to download brolang"
fi

install_from_source() {
    if command -v cargo >/dev/null 2>&1; then
        root="${INSTALL_DIR:-$HOME/.cargo}"
        say "building brolang from source with cargo (root: ${root})..."
        cargo install --path . --locked --root "${root}" || {
            die "cargo install failed. install Rust from https://rustup.rs and try again"
        }
        say "installed via cargo. run 'brolang --version' to verify"
    else
        die "no cargo found. install Rust from https://rust-lang.org and run this script again"
    fi
}

detect_target() {
    os="$(uname -s)"
    arch="$(uname -m)"
    case "${os}" in
        Linux)
            case "${arch}" in
                x86_64) echo "x86_64-unknown-linux-gnu" ;;
                aarch64 | arm64) echo "aarch64-unknown-linux-gnu" ;;
                *) echo "unsupported:linux:${arch}" ;;
            esac
            ;;
        Darwin)
            case "${arch}" in
                x86_64) echo "x86_64-apple-darwin" ;;
                arm64) echo "aarch64-apple-darwin" ;;
                *) echo "unsupported:macos:${arch}" ;;
            esac
            ;;
        *)
            echo "unsupported:${os}:${arch}"
            ;;
    esac
}

target="$(detect_target)"

case "${target}" in
    unsupported:*)
        say "no prebuilt binary for $(uname -s)/$(uname -m); falling back to cargo install"
        install_from_source
        exit 0
        ;;
esac

if [ -z "${INSTALL_DIR}" ]; then
    INSTALL_DIR="$HOME/.local/bin"
fi

tmp="$(mktemp -d)"
trap 'rm -rf "${tmp}"' EXIT

archive="${tmp}/brolang-${target}.tar.gz"
url="${BASE_URL}/brolang-${target}.tar.gz"
say "downloading ${url}"
if download "${url}" "${archive}"; then
    tar -xzf "${archive}" -C "${tmp}"
    bin="${tmp}/brolang"
else
    say "download failed; falling back to cargo install"
    install_from_source
    exit 0
fi

[ -x "${bin}" ] || die "downloaded binary is not executable"

mkdir -p "${INSTALL_DIR}"
cp "${bin}" "${INSTALL_DIR}/brolang"
chmod +x "${INSTALL_DIR}/brolang"

say "installed brolang to ${INSTALL_DIR}/brolang"
say "make sure ${INSTALL_DIR} is on your PATH, then:"
say "  brolang --version"
say "  brolang --help"
say "  brolang          # enter the REPL"