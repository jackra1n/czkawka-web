#!/bin/sh
set -e

mkdir -p /data

# Fast path: already running as non-root
if [ "$(id -u)" != "0" ]; then
    exec "$@"
fi

PUID=${PUID:-1000}
PGID=${PGID:-1000}

chown -R "${PUID}:${PGID}" /data
exec su-exec "${PUID}:${PGID}" env HOME="$HOME" "$@"
