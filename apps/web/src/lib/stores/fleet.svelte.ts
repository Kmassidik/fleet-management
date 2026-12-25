import { apiRequest } from '$lib/api/client';
import { session } from './session.svelte';

/* eslint-disable @typescript-eslint/no-explicit-any */
export const fleet = $state({
	loading: false,
	updatedAt: null as Date | null,
	health: 'unknown' as 'online' | 'offline' | 'unknown',
	board: null as any,
	vehicles: [] as any[],
	drivers: [] as any[],
	trips: [] as any[],
	compliance: null as any,
	fuel: [] as any[],
	maintenance: [] as any[],
	analytics: null as any,
	users: [] as any[],
	audits: [] as any[],
	iot: null as any
});

async function get(path: string): Promise<any> {
	try {
		return await apiRequest<any>(path);
	} catch {
		return null;
	}
}

export async function refreshAll(): Promise<void> {
	if (fleet.loading) return;
	fleet.loading = true;
	const role = session.user?.role;
	const staff = role === 'admin' || role === 'dispatcher';
	const admin = role === 'admin';

	const [health, board, v, d, tr, c, f, m, iot, an, u, au] = await Promise.all([
		get('/api/health'),
		get('/api/board/live'),
		get('/api/vehicles?limit=100'),
		get('/api/drivers?limit=100'),
		get('/api/trips?limit=100'),
		get('/api/compliance/alerts'),
		get('/api/fuel?limit=100'),
		get('/api/maintenance?limit=100'),
		get('/api/iot/status'),
		staff ? get('/api/analytics/costs') : Promise.resolve(null),
		admin ? get('/api/admin/users?limit=100') : Promise.resolve(null),
		admin ? get('/api/admin/audit-logs?limit=100') : Promise.resolve(null)
	]);

	fleet.health = health ? 'online' : 'offline';
	fleet.board = board;
	fleet.vehicles = v?.vehicles ?? [];
	fleet.drivers = d?.drivers ?? [];
	fleet.trips = tr?.trips ?? [];
	fleet.compliance = c;
	fleet.fuel = f?.fuel_logs ?? [];
	fleet.maintenance = m?.service_logs ?? [];
	fleet.iot = iot;
	fleet.analytics = an;
	fleet.users = u?.users ?? [];
	fleet.audits = au?.audit_logs ?? [];
	fleet.updatedAt = new Date();
	fleet.loading = false;
}

export function resetFleet(): void {
	fleet.board = null;
	fleet.vehicles = [];
	fleet.drivers = [];
	fleet.trips = [];
	fleet.compliance = null;
	fleet.fuel = [];
	fleet.maintenance = [];
	fleet.analytics = null;
	fleet.users = [];
	fleet.audits = [];
	fleet.updatedAt = null;
}

export const plateOf = (id?: string | null) =>
	fleet.vehicles.find((v) => v.id === id)?.plate_number ?? '—';
export const driverOf = (id?: string | null) =>
	fleet.drivers.find((d) => d.id === id)?.full_name ?? '—';
export const userOf = (id?: string | null) =>
	fleet.users.find((u) => u.id === id)?.full_name ?? (id ? id.slice(0, 8) : '—');
