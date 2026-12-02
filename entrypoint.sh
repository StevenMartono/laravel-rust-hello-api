#!/bin/sh
# Run pending migrations, then serve. --force keeps migrate non-interactive
# (APP_ENV=production otherwise prompts and the container hangs).
set -e

/app/hello-api migrate --force

exec /app/hello-api
