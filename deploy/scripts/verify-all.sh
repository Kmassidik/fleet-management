#!/usr/bin/env bash
set -euo pipefail

# Run ONLY on Fedora (kurnia-laptop)
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

echo "[verify-all] 1/3 Running Rust unit tests in Docker..."
docker run --rm -v "$ROOT_DIR/apps/api:/app:Z" -w /app rust:1-bookworm cargo test --lib

echo "[verify-all] 2/3 Running 750+ E2E, Security, UI & Bend Invariant Suite against live Fedora stack..."
set -a
[ -f .env ] && source .env
set +a
docker run --rm --network host \
  -e API_URL="http://127.0.0.1:${API_PORT:-8080}" \
  -e WEB_URL="http://127.0.0.1:${WEB_PORT:-3001}" \
  -e ADMIN_BOOTSTRAP_TOKEN="${ADMIN_BOOTSTRAP_TOKEN:-change_me_admin_bootstrap_token}" \
  -v "$ROOT_DIR:/repo:ro,Z" -w /repo \
  node:22-alpine node --test tests/e2e_suite.mjs

echo "[verify-all] 3/3 All verification suites PASSED!"
