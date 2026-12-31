#!/usr/bin/env bash
set -euo pipefail

version=${1:?Expected a stable Flutter version}
if [[ ! $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "::error::Expected a Flutter version such as 3.50.0" >&2
  exit 1
fi

extension=zip
case "$RUNNER_OS/$RUNNER_ARCH" in
  Linux/X64) platform=linux; archive_platform=linux; extension=tar.xz ;;
  macOS/X64) platform=macos; archive_platform=macos ;;
  macOS/ARM64) platform=macos; archive_platform=macos_arm64 ;;
  # The pinned releases provide one Windows SDK, including for ARM64 runners.
  Windows/X64|Windows/ARM64) platform=windows; archive_platform=windows ;;
  *) echo "::error::Unsupported Flutter runner $RUNNER_OS/$RUNNER_ARCH" >&2; exit 1 ;;
esac

install_dir="$RUNNER_TOOL_CACHE/flutter/$version/$RUNNER_ARCH/stable"
sdk="$install_dir/flutter"
if [[ ! -f "$sdk/bin/flutter" ]]; then
  mkdir -p "$install_dir"
  stage=$(mktemp -d "$install_dir/.install.XXXXXX")
  trap 'rm -rf -- "$stage"' EXIT
  archive_name="flutter_${archive_platform}_${version}-stable.${extension}"
  archive="$stage/$archive_name"
  releases=https://storage.googleapis.com/flutter_infra_release/releases
  url="$releases/stable/$platform/$archive_name"

  echo "Downloading $url"
  # Each curl invocation resumes at the current file size, including after a connection reset.
  for attempt in 1 2 3 4; do
    if curl --fail --location --silent --show-error --connect-timeout 15 \
      --speed-limit 1024 --speed-time 60 --continue-at - --output "$archive" "$url"; then
      break
    fi
    if (( attempt == 4 )); then
      echo "::error::Flutter SDK download failed after $attempt attempts" >&2
      exit 1
    fi
    echo "::warning::Flutter SDK download interrupted on attempt $attempt. Retrying."
    sleep "$((2 ** (attempt - 1)))"
  done

  case "$RUNNER_OS" in
    Linux) tar -xf "$archive" -C "$stage" ;;
    macOS) unzip -q "$archive" -d "$stage" ;;
    Windows) "$(cygpath -u "$SYSTEMROOT")/System32/tar.exe" -xf "$archive" -C "$stage" ;;
  esac
  if [[ ! -f "$stage/flutter/bin/flutter" || ! -f "$stage/flutter/bin/dart" ]]; then
    echo "::error::Flutter SDK archive is incomplete" >&2
    exit 1
  fi
  mv "$stage/flutter" "$install_dir/"
fi

pub_cache="$RUNNER_TEMP/flutter/pub-cache"
mkdir -p "$pub_cache"
if [[ $RUNNER_OS == Windows ]]; then
  sdk=$(cygpath -m "$sdk")
  pub_cache=$(cygpath -m "$pub_cache")
fi

export PUB_CACHE="$pub_cache"
"$sdk/bin/flutter" config --no-analytics --no-cli-animations
"$sdk/bin/flutter" --version
printf 'PUB_CACHE=%s\n' "$PUB_CACHE" >> "$GITHUB_ENV"
printf '%s\n' "$PUB_CACHE/bin" "$sdk/bin" >> "$GITHUB_PATH"
