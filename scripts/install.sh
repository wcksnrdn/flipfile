#!/usr/bin/env sh
# One-line installer for flipfile (macOS & Linux)
# Usage: curl -fsSL https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.sh | sh
#
# Every download is checked against the release's SHA256SUMS.txt before
# anything is installed. A missing or mismatched checksum stops the install.

set -eu

REPO="wcksnrdn/flipfile"

fail() {
  printf "Error: %s\n" "$1" >&2
  exit 1
}

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    fail "neither sha256sum nor shasum is available, so the download can't be verified."
  fi
}

# Downloads release asset $1 to $2 and checks it against SHA256SUMS.txt.
download_verified() {
  printf "=> Downloading %s...\n" "$1"
  curl -fL --progress-bar "${BASE_URL}/$1" -o "$2"

  EXPECTED="$(awk -v f="$1" '$2 == f || $2 == "*" f {print tolower($1); exit}' "$SUMS")"
  [ -n "$EXPECTED" ] || fail "$1 is not listed in SHA256SUMS.txt. Nothing was installed."
  ACTUAL="$(sha256_of "$2" | tr 'A-F' 'a-f')"
  if [ "$ACTUAL" != "$EXPECTED" ]; then
    fail "checksum mismatch for $1. Nothing was installed.
  expected: $EXPECTED
  got:      $ACTUAL"
  fi
  printf "=> Checksum OK (sha256 %s)\n" "$ACTUAL"
}

cleanup() {
  if [ -n "${MOUNT_POINT:-}" ] && [ -d "$MOUNT_POINT" ]; then
    hdiutil detach "$MOUNT_POINT" -quiet 2>/dev/null || true
  fi
  rm -rf "$TMP_DIR"
}

# Wrapped in main so a partially downloaded script never runs half-way.
main() {
  OS="$(uname -s)"
  ARCH="$(uname -m)"

  printf "=> Detecting latest flipfile release from GitHub (%s)...\n" "$REPO"
  TAG="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | grep '"tag_name":' | sed -E 's/.*"([^"]+)".*/\1/')"
  VERSION="${TAG#v}"
  [ -n "$VERSION" ] || fail "could not determine the latest release version."

  printf "=> Latest version: %s (%s / %s)\n" "$TAG" "$OS" "$ARCH"

  BASE_URL="https://github.com/${REPO}/releases/download/${TAG}"
  TMP_DIR="$(mktemp -d)"
  MOUNT_POINT=""
  trap cleanup EXIT

  SUMS="${TMP_DIR}/SHA256SUMS.txt"
  curl -fsSL "${BASE_URL}/SHA256SUMS.txt" -o "$SUMS" || fail "could not download SHA256SUMS.txt for ${TAG}."

  case "$OS" in
    Darwin)
      case "$ARCH" in
        arm64|aarch64) DMG_ARCH="aarch64" ;;
        x86_64)        DMG_ARCH="x64" ;;
        *) fail "unsupported macOS architecture: $ARCH" ;;
      esac
      DMG_PATH="${TMP_DIR}/flipfile.dmg"
      download_verified "flipfile_${VERSION}_${DMG_ARCH}.dmg" "$DMG_PATH"

      MOUNT_POINT="${TMP_DIR}/mnt"
      mkdir -p "$MOUNT_POINT"
      # hdiutil attach is deprecated from macOS 27; older systems lack diskutil image.
      if diskutil image attach --help >/dev/null 2>&1; then
        diskutil image attach --mountOptions nobrowse --readOnly --mountPoint "$MOUNT_POINT" "$DMG_PATH" >/dev/null
      else
        hdiutil attach "$DMG_PATH" -nobrowse -noautoopen -readonly -mountpoint "$MOUNT_POINT" >/dev/null
      fi
      printf "=> Installing flipfile.app to /Applications...\n"
      rm -rf "/Applications/flipfile.app"
      cp -R "${MOUNT_POINT}/flipfile.app" "/Applications/flipfile.app"
      hdiutil detach "$MOUNT_POINT" -quiet || true
      MOUNT_POINT=""
      printf "✓ flipfile %s installed to /Applications/flipfile.app\n" "$TAG"
      ;;

    Linux)
      if command -v dpkg >/dev/null 2>&1; then
        DEB_PATH="${TMP_DIR}/flipfile.deb"
        download_verified "flipfile_${VERSION}_amd64.deb" "$DEB_PATH"
        sudo apt-get install -y "$DEB_PATH"
        printf "✓ flipfile %s installed\n" "$TAG"
      else
        APPIMAGE_PATH="${TMP_DIR}/flipfile.AppImage"
        DEST="${HOME}/.local/bin/flipfile"
        download_verified "flipfile_${VERSION}_amd64.AppImage" "$APPIMAGE_PATH"
        mkdir -p "${HOME}/.local/bin"
        mv "$APPIMAGE_PATH" "$DEST"
        chmod +x "$DEST"
        printf "✓ flipfile %s installed to %s\n" "$TAG" "$DEST"
      fi
      ;;

    *)
      fail "unsupported OS: $OS. For Windows, use scripts/install.ps1."
      ;;
  esac
}

main "$@"
