#!/usr/bin/env sh
set -eu

dart=dart
if [ -n "${FLUTTER_ROOT:-}" ]; then
  dart="$FLUTTER_ROOT/bin/cache/dart-sdk/bin/dart"
fi
exec "$dart" "$(dirname "$0")/run_build_tool.dart" "$@"
