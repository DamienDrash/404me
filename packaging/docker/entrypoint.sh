#!/bin/sh
# Creates the encrypted database on the first start, with the caller's key, then runs 404me.
# The image itself has no database and no key, so a fresh /data volume never inherits one
# that was made with someone else's key. init writes to stderr: stdout belongs to MCP.
set -e
if [ -n "${FOUR04ME_DB_KEY:-}" ] && [ ! -e "${FOUR04ME_HOME:-/data}/404me.db" ]; then
  404me init >&2
elif [ -z "${FOUR04ME_DB_KEY:-}" ]; then
  echo "404me: FOUR04ME_DB_KEY is not set (64 hex characters, e.g. from 'openssl rand -hex 32'); a container has no keychain." >&2
fi
exec 404me "$@"
