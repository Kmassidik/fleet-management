#!/usr/bin/env bash
set -euo pipefail

# Run ONLY on the Fedora host. Builds the driver APK inside Docker and
# serves it on the LAN so a phone can download it directly.
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

OUT_DIR="apps/mobile/dist-apk"
APK_PORT="${APK_PORT:-3002}"

echo "[build-apk] Building FleetOS Driver APK in Docker (first run downloads the Android SDK, ~5-10 min)..."
docker build \
  -f deploy/docker/android-apk.Dockerfile \
  --target out \
  --output "type=local,dest=${OUT_DIR}" \
  apps/mobile

APK="${OUT_DIR}/fleetos-driver-debug.apk"
ls -lh "$APK"

# Serve the APK on the LAN (replaces any previous server container).
docker rm -f fleet-apk-server >/dev/null 2>&1 || true
docker run -d --name fleet-apk-server --restart unless-stopped \
  -p "0.0.0.0:${APK_PORT}:80" \
  -v "$ROOT_DIR/${OUT_DIR}:/usr/share/nginx/html:ro" \
  nginx:alpine >/dev/null

LAN_IP="$(hostname -I | awk '{print $1}')"
echo "[build-apk] Done. Download on your phone: http://${LAN_IP}:${APK_PORT}/fleetos-driver-debug.apk"
