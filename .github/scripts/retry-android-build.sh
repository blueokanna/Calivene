#!/usr/bin/env bash
set -o pipefail

log=$(mktemp) || exit 1
mirror_init=
trap 'rm -f -- "$log"; if [[ -n $mirror_init ]]; then rm -f -- "$mirror_init"; fi' EXIT

for attempt in 1 2 3; do
  if "$@" 2>&1 | tee "$log"; then
    exit 0
  else
    status=$?
  fi
  if [[ $attempt == 3 ]] || ! grep -qE 'HTTP 429|status code 429' "$log"; then
    exit "$status"
  fi
  if [[ -z $mirror_init ]]; then
    init_dir="${GRADLE_USER_HOME:-$HOME/.gradle}/init.d"
    mkdir -p -- "$init_dir" || exit "$status"
    mirror_init=$(mktemp "$init_dir/calivene-kotlin-mirror-XXXXXX.gradle") || exit "$status"
    cp -- "${BASH_SOURCE[0]%/*}/kotlin-maven-mirror.gradle" "$mirror_init" || exit "$status"
  fi
  delay=$((30 * attempt))
  echo "Dependency server returned HTTP 429. Retrying in $delay seconds."
  sleep "$delay"
done
