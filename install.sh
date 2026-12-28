#!/bin/sh
# Installs the `rexkit` command on macOS and Linux:
#   curl -fsSL https://raw.githubusercontent.com/ZBGC/rexkit/main/install.sh | sh
#
# REXKIT_INSTALL_DIR  where to put it. ~/.local/bin if you don't say
# REXKIT_DOWNLOAD     another address or directory to get it from, such as an older release
set -eu

main() {
  case "$(uname -s)" in
    Darwin) os=macos ;;
    Linux) os=linux ;;
    *) fail "there is no download for $(uname -s). With Rust: cargo install rexkit-cli" ;;
  esac
  case "$(uname -m)" in
    arm64 | aarch64) arch=aarch64 ;;
    x86_64 | amd64) arch=x86_64 ;;
    *) fail "there is no download for $(uname -m). With Rust: cargo install rexkit-cli" ;;
  esac
  from=${REXKIT_DOWNLOAD:-https://github.com/ZBGC/rexkit/releases/latest/download}
  dir=${REXKIT_INSTALL_DIR:-$HOME/.local/bin}
  file=rexkit-$os-$arch.tar.gz

  temp=$(mktemp -d)
  trap 'rm -rf "$temp"' EXIT
  get "$file"
  get "$file.sha256"
  if command -v sha256sum >/dev/null; then sum=$(sha256sum "$temp/$file")
  else sum=$(shasum -a 256 "$temp/$file"); fi
  read -r expected _ <"$temp/$file.sha256"
  [ "${sum%% *}" = "$expected" ] || fail "the download is damaged. Try again"

  tar -xzf "$temp/$file" -C "$temp" rexkit
  mkdir -p "$dir"
  # Moved into place, because a program that runs can't be written over.
  cp "$temp/rexkit" "$dir/.rexkit.new"
  chmod 755 "$dir/.rexkit.new"
  mv -f "$dir/.rexkit.new" "$dir/rexkit"
  echo "Installed $("$dir/rexkit" --version) in $dir"
  case ":$PATH:" in
    *":$dir:"*) echo "Start with: rexkit new my-block" ;;
    *) echo "Add $dir to your PATH, and then start with: rexkit new my-block" ;;
  esac
}

get() {
  if [ -d "$from" ]; then cp "$from/$1" "$temp/$1"
  else curl -fsSL --retry 2 -o "$temp/$1" "$from/$1" || fail "can't download $from/$1"; fi
}

fail() {
  echo "rexkit: $1" >&2
  exit 1
}

# At the end, so that nothing runs if only a part of this file arrives.
main
