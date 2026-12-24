-- 0004_maintenance_and_compliance.sql
-- Module 3: Maintenance, Service Logs & KIR / STNK Reminders

CREATE TABLE IF NOT EXISTS service_logs (
    id UUID PRIMARY KEY,
    vehicle_id UUID NOT NULL REFERENCES vehicles(id) ON DELETE CASCADE,
    service_date DATE NOT NULL,
    workshop_name TEXT NOT NULL,
    service_type TEXT NOT NULL CHECK (service_type IN ('oil_change', 'tires', 'brakes', 'repair', 'tax_kir', 'other')),
    odometer_km BIGINT NOT NULL CHECK (odometer_km >= 0),
    cost_rp BIGINT NOT NULL CHECK (cost_rp >= 0),
    next_service_km BIGINT CHECK (next_service_km >= 0),
    next_service_date DATE,
    notes TEXT NOT NULL DEFAULT '',
    receipt_url TEXT,
    created_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_service_logs_vehicle ON service_logs(vehicle_id);
CREATE INDEX IF NOT EXISTS idx_service_logs_date ON service_logs(service_date DESC);
