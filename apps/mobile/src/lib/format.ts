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
	return d ? d.toLocaleDateString('id-ID', { day: '2-digit', month: 'short', year: 'numeric' }) : '—';
}

export function formatDateTime(s?: string | null): string {
	const d = toDate(s);
	return d
		? d.toLocaleString('id-ID', { weekday: 'short', day: '2-digit', month: 'short', hour: '2-digit', minute: '2-digit' })
		: '—';
}

export function daysUntil(s?: string | null): number | null {
	const d = toDate(s);
	if (!d) return null;
	const today = new Date();
	today.setHours(0, 0, 0, 0);
	return Math.round((d.getTime() - today.getTime()) / 86_400_000);
}

export const FUEL_TYPES: [string, string][] = [
	['solar_biosolar', 'Solar'],
	['dexlite', 'Dexlite'],
	['pertalite', 'Pertalite'],
	['pertamax', 'Pertamax']
];
export const fuelLabel = (k: string) => FUEL_TYPES.find(([key]) => key === k)?.[1] ?? k;
export const simLabel = (k: string) =>
	({ sim_a: 'SIM A', sim_b1: 'SIM B1', sim_b2: 'SIM B2' })[k] ?? k;

export function statusTone(s: string): string {
	if (s === 'completed') return 'ok';
	if (s === 'in_progress') return 'info';
	if (s === 'scheduled') return 'warn';
	if (s === 'cancelled') return 'danger';
	return 'mute';
}
