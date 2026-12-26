#!/bin/sh
set -eu

# Builds an installable Alpine Linux aarch64 (.apk) package.
# Run directly on Nokia 2.1 (Alpine/Nura) OR on an x86_64 host with Docker + qemu-user-static.

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
REPO_ROOT="$(CDPATH= cd -- "$SCRIPT_DIR/.." && pwd)"

if [ "$(uname -m)" = "aarch64" ] && command -v abuild >/dev/null 2>&1; then
    cd "$REPO_ROOT/packaging/alpine"
    abuild-keygen -a -n || true
    abuild -r
    echo "APK built under: $HOME/packages/"
else
    echo "Cross-building aarch64 APK inside alpine:edge container..."
    docker run --rm --platform linux/arm64 \
        -v "$REPO_ROOT:/work" \
        -w /work/packaging/alpine \
        alpine:edge sh -eu -c '
            apk add --no-cache alpine-sdk cargo rust pkgconf gtk4.0-dev libadwaita-dev musl-dev
            adduser -D builder && addgroup builder abuild
            chown -R builder:builder /work
            su builder -c "abuild-keygen -a -n && abuild -r"
            mkdir -p /work/dist
            cp /home/builder/packages/*/aarch64/rf-phosh-*.apk /work/dist/
        '
    echo "APK ready in: $REPO_ROOT/dist/"
fi
