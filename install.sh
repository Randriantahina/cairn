#!/bin/sh
# Install the cairn binary from GitHub Releases (Linux / macOS).
#
#   curl -fsSL https://raw.githubusercontent.com/Randriantahina/cairn/main/install.sh | sh
#
# Environment:
#   CAIRN_VERSION      tag to install (default: latest), e.g. v0.2.0
#   CAIRN_INSTALL_DIR  destination directory (default: ~/.local/bin)
set -eu

REPO="Randriantahina/cairn"
VERSION="${CAIRN_VERSION:-latest}"
INSTALL_DIR="${CAIRN_INSTALL_DIR:-$HOME/.local/bin}"

say() { printf 'cairn-install: %s\n' "$1"; }
fail() { printf 'cairn-install: error: %s\n' "$1" >&2; exit 1; }

need() { command -v "$1" >/dev/null 2>&1 || fail "'$1' is required"; }

detect_target() {
    os=$(uname -s)
    arch=$(uname -m)
    case "$arch" in
        x86_64 | amd64) arch=x86_64 ;;
        aarch64 | arm64) arch=aarch64 ;;
        *) fail "unsupported architecture: $arch" ;;
    esac
    case "$os" in
        Linux) echo "${arch}-unknown-linux-musl" ;;
        Darwin) echo "${arch}-apple-darwin" ;;
        *) fail "unsupported OS: $os" ;;
    esac
}

download() {
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$1" -o "$2"
    elif command -v wget >/dev/null 2>&1; then
        wget -qO "$2" "$1"
    else
        fail "'curl' or 'wget' is required"
    fi
}

verify() {
    expected=$(cut -d ' ' -f 1 "$2")
    if command -v sha256sum >/dev/null 2>&1; then
        actual=$(sha256sum "$1" | cut -d ' ' -f 1)
    elif command -v shasum >/dev/null 2>&1; then
        actual=$(shasum -a 256 "$1" | cut -d ' ' -f 1)
    else
        say "no sha256 tool found, skipping checksum verification"
        return 0
    fi
    [ "$expected" = "$actual" ] || fail "checksum mismatch for $1"
}

main() {
    need uname
    need tar
    target=$(detect_target)
    archive="cairn-${target}.tar.gz"

    if [ "$VERSION" = "latest" ]; then
        base="https://github.com/${REPO}/releases/latest/download"
    else
        base="https://github.com/${REPO}/releases/download/${VERSION}"
    fi

    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT INT TERM

    say "downloading ${archive} (${VERSION})"
    download "${base}/${archive}" "${tmp}/${archive}"
    download "${base}/${archive}.sha256" "${tmp}/${archive}.sha256"
    verify "${tmp}/${archive}" "${tmp}/${archive}.sha256"

    tar -xzf "${tmp}/${archive}" -C "$tmp"
    mkdir -p "$INSTALL_DIR"
    install -m 755 "${tmp}/cairn" "${INSTALL_DIR}/cairn" 2>/dev/null \
        || { cp "${tmp}/cairn" "${INSTALL_DIR}/cairn" && chmod 755 "${INSTALL_DIR}/cairn"; }

    say "installed ${INSTALL_DIR}/cairn"
    case ":$PATH:" in
        *":${INSTALL_DIR}:"*) ;;
        *) say "add ${INSTALL_DIR} to your PATH to run 'cairn'" ;;
    esac
}

main "$@"
