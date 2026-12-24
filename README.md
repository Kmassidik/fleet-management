# Fleet Management

Self-hosted Fleet Management & IoT GPS Tracking platform targeting **Fedora 44**.

## Folder Structure
```text
fleet-management/
├── README.md
├── docs/
│   ├── PRD.md            # Product Requirements Document (v1 modules & roles)
│   └── ARCHITECTURE.md   # Locked Rust + NATS + Postgres + Mobile APK + IoT design
├── apps/
│   ├── api/              # Rust backend (axum + sqlx + async-nats + IoT ingest)
│   ├── web/              # Admin & Dispatcher dashboard (SvelteKit 5 + Tailwind CSS 4)
│   ├── mobile/           # Driver Android APK (Tailwind UI wrapped for APK build)
│   └── iot/              # LilyGO TTGO T-A7670G R2 (ESP32 + 4G LTE + GPS) firmware & protocol
└── deploy/
    └── .gitkeep          # Fedora 44 Podman/Docker Compose (Postgres, NATS, MQTT)
```

## Status
- [x] Project folder & `apps/` monorepo scaffolded (`api`, `web`, `mobile`, `iot`, `deploy`)
- [x] `docs/PRD.md` drafted
- [x] `docs/ARCHITECTURE.md` locked (Rust + Postgres 16 + NATS JetStream + Fedora 44)
- [ ] Scaffold `deploy/compose.yml` & `apps/api` (Rust)
- [ ] Scaffold `apps/web`, `apps/mobile` (APK), and `apps/iot` (T-A7670G R2)
