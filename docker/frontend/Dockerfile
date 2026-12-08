FROM node:24-alpine

# The container runs as the host user (see docker-compose.yml), whose home may not be writable.
ENV npm_config_cache=/tmp/npm-cache \
    npm_config_update_notifier=false

WORKDIR /var/www/frontend

COPY docker/frontend/entrypoint.sh /usr/local/bin/entrypoint.sh
RUN chmod +x /usr/local/bin/entrypoint.sh

EXPOSE 9000

ENTRYPOINT ["entrypoint.sh"]
# Listen on every interface so the host can reach the dev server through the published port.
CMD ["npx", "quasar", "dev", "--hostname", "0.0.0.0"]
