#!/bin/sh
set -e

# First boot on a fresh clone: install deps and bootstrap the env file.
if [ ! -f vendor/autoload.php ]; then
    composer install --no-interaction --prefer-dist
fi

if [ ! -f .env ]; then
    cp .env.example .env
    php artisan key:generate --force
fi

exec "$@"
