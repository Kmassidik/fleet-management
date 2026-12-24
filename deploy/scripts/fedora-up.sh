#!/usr/bin/env bash
set -euo pipefail

# Run ONLY on Fedora host (kurnia-laptop)
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

if [ ! -f .env ]; then
  cp .env.example .env
  echo "[fedora-up] Created .env from .env.example — edit secrets before production use."
fi

echo "[fedora-up] Building and starting Fleet Management stack..."
docker compose --env-file .env -f deploy/compose.yml up -d --build

echo "[fedora-up] Waiting for fleet-api health..."
for i in $(seq 1 30); do
  if curl -fsS "http://127.0.0.1:${API_PORT:-8080}/api/health" >/dev/null 2>&1; then
    echo "[fedora-up] fleet-api is healthy!"
    LAN_IP="$(hostname -I | awk '{print $1}')"
    echo "[fedora-up] LAN API URL: http://${LAN_IP}:${API_PORT:-8080}/api/health"
    echo "[fedora-up] LAN WEB URL: http://${LAN_IP}:${WEB_PORT:-3001}"
    exit 0
  fi
  sleep 2
done

echo "[fedora-up] ERROR: fleet-api did not become healthy in time."
docker compose --env-file .env -f deploy/compose.yml logs --tail=60 fleet-api
exit 1
