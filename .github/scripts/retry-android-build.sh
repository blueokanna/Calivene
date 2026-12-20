#!/usr/bin/env bash
set -o pipefail

log=$(mktemp) || exit 1
trap 'rm -f -- "$log"' EXIT

for attempt in 1 2 3; do
  if "$@" 2>&1 | tee "$log"; then
    exit 0
  else
    status=$?
  fi
  if [[ $attempt == 3 ]] || ! grep -qE 'HTTP 429|status code 429' "$log"; then
    exit "$status"
  fi
  delay=$((30 * attempt))
  echo "Dependency server returned HTTP 429. Retrying in $delay seconds."
  sleep "$delay"
done
