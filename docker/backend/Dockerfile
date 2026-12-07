FROM php:8.4-cli-alpine

# System deps + PHP extensions required by Laravel/PostgreSQL
RUN apk add --no-cache git unzip libpq-dev icu-dev libzip-dev \
    && docker-php-ext-install pdo_pgsql intl zip bcmath

COPY --from=composer:2 /usr/bin/composer /usr/bin/composer

# The container runs as the host user (see docker-compose.yml), whose home is not writable.
ENV COMPOSER_HOME=/tmp/composer

WORKDIR /var/www/backend

COPY docker/backend/entrypoint.sh /usr/local/bin/entrypoint.sh
RUN chmod +x /usr/local/bin/entrypoint.sh

EXPOSE 8000

ENTRYPOINT ["entrypoint.sh"]
CMD ["php", "artisan", "serve", "--host=0.0.0.0", "--port=8000"]
