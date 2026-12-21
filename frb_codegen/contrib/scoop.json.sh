#!/bin/sh
# Used to bootstrap a Scoop package.
# If updating, prefer using the CI workflow to this script.
set -eu
REPO="https://github.com/blueokanna/Calivene"
NAME="calivene_codegen"
REPO_ROOT=$(CDPATH= cd "$(dirname "$0")/../.." && pwd)
METADATA=$(cargo metadata --manifest-path "$REPO_ROOT/Cargo.toml" --locked --no-deps --format-version 1)
MANIFEST=$(printf '%s' "$METADATA" | jq -ce '.packages[] | select(.name == "calivene")')
VERSION=$(printf '%s' "$MANIFEST" | jq -er '.version')
DESCRIPTION=$(printf '%s' "$MANIFEST" | jq -ce '.description')
LICENSE=$(printf '%s' "$MANIFEST" | jq -ce '.license')
TAG="v$VERSION"
URL64="$REPO/releases/download/$TAG/$NAME-x86_64-pc-windows-msvc-$TAG.zip"
URL32="$REPO/releases/download/$TAG/$NAME-i686-pc-windows-msvc-$TAG.zip"
HASH64=$(curl -fsSL "$URL64.sha256")
HASH32=$(curl -fsSL "$URL32.sha256")
for hash in "$HASH64" "$HASH32"; do
    case "$hash" in
        ''|*[!0123456789abcdefABCDEF]*) exit 1 ;;
    esac
    test "${#hash}" -eq 64
done

cat <<EOF
{
    "version": "$VERSION",
    "description": $DESCRIPTION,
    "homepage": "$REPO",
    "license": $LICENSE,
    "architecture": {
        "64bit": {
            "url": "$URL64",
            "hash": "$HASH64"
        },
        "32bit": {
            "url": "$URL32",
            "hash": "$HASH32"
        }
    },
    "bin": "$NAME.exe",
    "checkver": {
        "github": "$REPO"
    },
    "autoupdate": {
        "architecture": {
            "64bit": {
                "url": "$REPO/releases/download/v\$version/$NAME-x86_64-pc-windows-msvc-v\$version.zip",
                "hash": {
                    "url": "\$baseurl/$NAME-x86_64-pc-windows-msvc-v\$version.zip.sha256"
                }
            },
            "32bit": {
                "url": "$REPO/releases/download/v\$version/$NAME-i686-pc-windows-msvc-v\$version.zip",
                "hash": {
                    "url": "\$baseurl/$NAME-i686-pc-windows-msvc-v\$version.zip.sha256"
                }
            }
        }
    }
}
EOF
