export type Level = 'expired' | 'due_soon' | 'valid';
export type Tone = 'ok' | 'info' | 'warn' | 'danger' | 'mute';

export function formatRp(n: number | null | undefined): string {
	return new Intl.NumberFormat('id-ID', {
		style: 'currency',
		currency: 'IDR',
		maximumFractionDigits: 0
	}).format(Number(n) || 0);
}

export function formatNum(n: number | null | undefined, digits = 0): string {
	return new Intl.NumberFormat('id-ID', { maximumFractionDigits: digits }).format(Number(n) || 0);
}

function toDate(s?: string | null): Date | null {
	if (!s) return null;
	const d = new Date(s.length === 10 ? `${s}T00:00:00` : s);
	return Number.isNaN(d.getTime()) ? null : d;
}

export function formatDate(s?: string | null): string {
	const d = toDate(s);
	return d
		? d.toLocaleDateString('id-ID', { day: '2-digit', month: 'short', year: 'numeric' })
		: '—';
}

export function formatDateTime(s?: string | null): string {
	const d = toDate(s);
	return d
		? d.toLocaleString('id-ID', {
				day: '2-digit',
				month: 'short',
				hour: '2-digit',
				minute: '2-digit'
			})
		: '—';
}

export function formatTime(d: Date | null): string {
	return d ? d.toLocaleTimeString('id-ID', { hour: '2-digit', minute: '2-digit' }) : '—';
}

export function daysUntil(s?: string | null): number | null {
	const d = toDate(s);
	if (!d) return null;
	const today = new Date();
	today.setHours(0, 0, 0, 0);
	return Math.round((d.getTime() - today.getTime()) / 86_400_000);
}

export function levelOf(days: number): Level {
	if (days < 0) return 'expired';
	if (days <= 30) return 'due_soon';
	return 'valid';
}

export function statusTone(s: string): Tone {
	switch (s) {
		case 'available':
		case 'completed':
		case 'valid':
		case 'admin':
			return 'ok';
		case 'on_trip':
		case 'in_progress':
		case 'on_duty':
		case 'dispatcher':
			return 'info';
		case 'maintenance':
		case 'due_soon':
		case 'scheduled':
		case 'soon':
			return 'warn';
		case 'expired':
		case 'cancelled':
			return 'danger';
		default:
			return 'mute';
	}
}

export const VEHICLE_TYPES: [string, string][] = [
	['blind_van', 'Blind Van'],
	['engkel_cde', 'Engkel / CDE'],
	['cdd', 'CDD'],
	['pickup', 'Pickup'],
	['mpv', 'MPV']
];
export const SIM_TYPES: [string, string][] = [
	['sim_a', 'SIM A'],
	['sim_b1', 'SIM B1'],
	['sim_b2', 'SIM B2']
];
export const FUEL_TYPES: [string, string][] = [
	['solar_biosolar', 'Solar / Biosolar'],
	['dexlite', 'Dexlite'],
	['pertalite', 'Pertalite'],
	['pertamax', 'Pertamax']
];
export const SERVICE_TYPES = ['oil_change', 'tires', 'brakes', 'repair', 'tax_kir', 'other'];

const lookup = (list: [string, string][], key: string) =>
	list.find(([k]) => k === key)?.[1] ?? key;
export const typeLabel = (k: string) => lookup(VEHICLE_TYPES, k);
export const simLabel = (k: string) => lookup(SIM_TYPES, k);
export const fuelLabel = (k: string) => lookup(FUEL_TYPES, k);

export interface VehicleDoc {
	key: string;
	date: string | null;
	span: number;
	days: number | null;
	level: Level | null;
}

export function vehicleDocs(v: any): VehicleDoc[] {
	return [
		{ key: 'vehicles.stnkAnnual', date: v.stnk_annual_expiry, span: 365 },
		{ key: 'vehicles.stnk5', date: v.stnk_5year_expiry, span: 1825 },
		{ key: 'vehicles.kir', date: v.kir_expiry, span: 182 },
		{ key: 'vehicles.insurance', date: v.insurance_expiry, span: 365 }
	].map((d) => {
		const days = daysUntil(d.date);
		return { ...d, days, level: days === null ? null : levelOf(days) };
	});
}

export function vehicleDocLevel(v: any): Level | null {
	const levels = vehicleDocs(v)
		.map((d) => d.level)
		.filter(Boolean);
	if (!levels.length) return null;
	if (levels.includes('expired')) return 'expired';
	if (levels.includes('due_soon')) return 'due_soon';
	return 'valid';
}

function localISO(): string {
	const d = new Date();
	return new Date(d.getTime() - d.getTimezoneOffset() * 60_000).toISOString();
}
export const todayISO = () => localISO().slice(0, 10);
export const nowLocalInput = () => localISO().slice(0, 16);
