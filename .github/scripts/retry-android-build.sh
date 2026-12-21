#!/usr/bin/env bash
set -o pipefail

log=$(mktemp) || exit 1
mirror_init=
trap 'rm -f -- "$log"; if [[ -n $mirror_init ]]; then rm -f -- "$mirror_init"; fi' EXIT

maven_url='https://(repo\.maven\.apache\.org|repo1\.maven\.org|maven-central\.storage-download\.googleapis\.com)/maven2/'
rate_limit='(HTTP 429|status code 429)'

for attempt in 1 2 3; do
  if "$@" 2>&1 | tee "$log"; then
    exit 0
  else
    status=$?
  fi
  if [[ $attempt == 3 ]] || ! grep -qiE "$rate_limit.*$maven_url|$maven_url.*$rate_limit" "$log"; then
    exit "$status"
  fi
  if [[ -z $mirror_init ]]; then
    init_dir="${GRADLE_USER_HOME:-$HOME/.gradle}/init.d"
    mkdir -p -- "$init_dir" || exit "$status"
    mirror_init=$(mktemp "$init_dir/calivene-maven-central-mirror-XXXXXX.gradle") || exit "$status"
    cp -- "${BASH_SOURCE[0]%/*}/maven-central-mirror.gradle" "$mirror_init" || exit "$status"
  fi
  delay=$((30 * attempt))
  echo "Maven Central or its mirror returned HTTP 429. Retrying with the mirror in $delay seconds."
  sleep "$delay"
done
