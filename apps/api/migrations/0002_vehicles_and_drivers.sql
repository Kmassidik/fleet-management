-- 0002_vehicles_and_drivers.sql
-- Module 1: Vehicles & Drivers Directory (Indonesia STNK / KIR / Insurance / SIM)

CREATE TABLE IF NOT EXISTS vehicles (
    id UUID PRIMARY KEY,
    plate_number TEXT NOT NULL UNIQUE,
    brand TEXT NOT NULL,
    model TEXT NOT NULL,
    year INT NOT NULL CHECK (year BETWEEN 1970 AND 2100),
    vehicle_type TEXT NOT NULL CHECK (vehicle_type IN ('blind_van', 'engkel_cde', 'cdd', 'pickup', 'mpv')),
    odometer_km BIGINT NOT NULL DEFAULT 0 CHECK (odometer_km >= 0),
    status TEXT NOT NULL DEFAULT 'available' CHECK (status IN ('available', 'on_trip', 'maintenance', 'inactive')),
    stnk_annual_expiry DATE,
    stnk_5year_expiry DATE,
    kir_expiry DATE,
    insurance_expiry DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_vehicles_status ON vehicles(status);
CREATE INDEX IF NOT EXISTS idx_vehicles_type ON vehicles(vehicle_type);

CREATE TABLE IF NOT EXISTS drivers (
    id UUID PRIMARY KEY,
    user_id UUID UNIQUE REFERENCES users(id) ON DELETE SET NULL,
    full_name TEXT NOT NULL,
    phone_wa TEXT NOT NULL,
    sim_type TEXT NOT NULL CHECK (sim_type IN ('sim_a', 'sim_b1', 'sim_b2')),
    sim_expiry DATE NOT NULL,
    assigned_vehicle_id UUID REFERENCES vehicles(id) ON DELETE SET NULL,
    status TEXT NOT NULL DEFAULT 'available' CHECK (status IN ('available', 'on_duty', 'off')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_drivers_status ON drivers(status);
CREATE INDEX IF NOT EXISTS idx_drivers_sim_expiry ON drivers(sim_expiry);
