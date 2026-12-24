-- 0003_trips_and_dispatch.sql
-- Module 2: Trips / Dispatch & Live Status Board

CREATE TABLE IF NOT EXISTS trips (
    id UUID PRIMARY KEY,
    vehicle_id UUID NOT NULL REFERENCES vehicles(id) ON DELETE RESTRICT,
    driver_id UUID NOT NULL REFERENCES drivers(id) ON DELETE RESTRICT,
    origin TEXT NOT NULL,
    destination TEXT NOT NULL,
    cargo_notes TEXT NOT NULL DEFAULT '',
    scheduled_departure TIMESTAMPTZ NOT NULL,
    started_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    start_odometer_km BIGINT CHECK (start_odometer_km >= 0),
    end_odometer_km BIGINT CHECK (end_odometer_km >= 0),
    distance_km BIGINT CHECK (distance_km >= 0),
    status TEXT NOT NULL DEFAULT 'scheduled' CHECK (status IN ('scheduled', 'in_progress', 'completed', 'cancelled')),
    created_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_trips_status ON trips(status);
CREATE INDEX IF NOT EXISTS idx_trips_vehicle ON trips(vehicle_id);
CREATE INDEX IF NOT EXISTS idx_trips_driver ON trips(driver_id);
CREATE INDEX IF NOT EXISTS idx_trips_scheduled ON trips(scheduled_departure DESC);
