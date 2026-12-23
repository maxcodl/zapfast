#!/bin/sh
# Installs this fork's ZapFast on 64-bit Linux, for you alone and without
# sudo, or updates the copy you have:
#
#   curl -fsSL https://raw.githubusercontent.com/maxcodl/zapfast/main/install.sh | sh
#
# It unpacks the newest release into ~/.local, with an entry in the app menu.
# NixOS cannot run a program built elsewhere, so there Nix builds ZapFast.
#
# For tests: ZAPFAST_ARCHIVE is a release archive already on this computer,
# and ZAPFAST_OS_RELEASE another os-release file.
#
# Everything runs from main, called on the last line, so a download cut short
# runs nothing.
set -eu

REPO=maxcodl/zapfast

die() {
  printf 'ZapFast was not installed: %s\n' "$1" >&2
  exit 1
}

# Builds ZapFast with Nix, or updates the copy it built before.
install_with_nix() {
  command -v nix >/dev/null 2>&1 || die "the nix command is missing."
  echo "NixOS: Nix builds ZapFast here, which can take a long time the first time."
  with_flakes() { nix --extra-experimental-features 'nix-command flakes' "$@"; }
  if with_flakes profile list 2>/dev/null | grep -qi "github:$REPO"; then
    with_flakes profile upgrade zapfast
  else
    with_flakes profile install "github:$REPO"
  fi
  echo "Done. Open ZapFast from the app menu, or run: zapfast"
}

install_release() {
  for tool in tar bash awk; do
    command -v "$tool" >/dev/null 2>&1 || die "it needs $tool."
  done
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  archive=${ZAPFAST_ARCHIVE:-}
  if [ -z "$archive" ]; then
    command -v curl >/dev/null 2>&1 || die "it needs curl."
    # The newest release's page ends in its version.
    page=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest") ||
      die "GitHub could not be reached."
    version=${page##*/}
    archive="$work/zapfast.tar.gz"
    echo "Downloading ZapFast $version..."
    curl -fL --progress-bar -o "$archive" \
      "https://github.com/$REPO/releases/download/$version/ZapFast-$version-linux.tar.gz" ||
      die "release $version has no Linux download."
  fi
  tar xzf "$archive" -C "$work"
  bash "$work"/ZapFast-*-linux/install.sh

  app="$HOME/.local/bin/zapfast"
  missing=$(ldd "$app" 2>&1 | grep 'not found' || true)
  if [ -n "$missing" ]; then
    printf '\nZapFast is installed, but this system lacks something it needs:\n%s\n' "$missing" >&2
    echo "Install ALSA (libasound) and PipeWire (libpipewire) with your package manager." >&2
    echo "A GLIBC version in the list means this Linux is too old: it needs 2.36 or newer." >&2
    exit 1
  fi
}

main() {
  [ "$(uname -s)" = Linux ] || die "this installer is for Linux only."
  [ "$(id -u)" -ne 0 ] || [ -n "${ZAPFAST_ARCHIVE:-}" ] || die "run it as yourself, without sudo."
  if grep -qE '^ID="?nixos"?$' "${ZAPFAST_OS_RELEASE:-/etc/os-release}" 2>/dev/null; then
    install_with_nix
    return
  fi
  [ "$(uname -m)" = x86_64 ] || die "there is only a 64-bit Intel/AMD version, and this is $(uname -m)."
  install_release
}

main "$@"
