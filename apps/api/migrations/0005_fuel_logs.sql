-- 0005_fuel_logs.sql
-- Module 4: Fuel Logs & Cost Analytics (Rp)

CREATE TABLE IF NOT EXISTS fuel_logs (
    id UUID PRIMARY KEY,
    vehicle_id UUID NOT NULL REFERENCES vehicles(id) ON DELETE CASCADE,
    driver_id UUID REFERENCES drivers(id) ON DELETE SET NULL,
    trip_id UUID REFERENCES trips(id) ON DELETE SET NULL,
    logged_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    fuel_type TEXT NOT NULL CHECK (fuel_type IN ('solar_biosolar', 'dexlite', 'pertalite', 'pertamax')),
    liters DOUBLE PRECISION NOT NULL CHECK (liters > 0),
    total_cost_rp BIGINT NOT NULL CHECK (total_cost_rp >= 0),
    odometer_km BIGINT NOT NULL CHECK (odometer_km >= 0),
    receipt_url TEXT,
    created_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_fuel_logs_vehicle ON fuel_logs(vehicle_id);
CREATE INDEX IF NOT EXISTS idx_fuel_logs_logged_at ON fuel_logs(logged_at DESC);
