export interface AuthUser {
	id: string;
	email: string;
	full_name: string;
	role: 'admin' | 'dispatcher' | 'driver';
}

export function getApiBase(): string {
	if (typeof window === 'undefined') return 'http://fleet-api:8080';
	const saved = localStorage.getItem('fleet_api_base');
	if (saved) return saved;
	return `${window.location.protocol}//${window.location.hostname}:8080`;
}

export function getToken(): string | null {
	if (typeof window === 'undefined') return null;
	return localStorage.getItem('fleet_token');
}

export function setToken(token: string | null): void {
	if (typeof window === 'undefined') return;
	if (token) localStorage.setItem('fleet_token', token);
	else localStorage.removeItem('fleet_token');
}

export async function apiRequest<T>(path: string, init: RequestInit = {}): Promise<T> {
	const token = getToken();
	const headers = new Headers(init.headers);
	headers.set('Content-Type', 'application/json');
	if (token) headers.set('Authorization', `Bearer ${token}`);

	const res = await fetch(`${getApiBase()}${path}`, { ...init, headers });
	const data = await res.json().catch(() => ({}));
	if (!res.ok) {
		throw new Error(data.message || data.error || `HTTP ${res.status}`);
	}
	return data as T;
}

export function formatRp(amount: number): string {
	return new Intl.NumberFormat('id-ID', {
		style: 'currency',
		currency: 'IDR',
		maximumFractionDigits: 0
	}).format(amount || 0);
}

export async function uploadReceipt(file: File): Promise<string> {
	const token = getToken();
	const fd = new FormData();
	fd.append('file', file);
	const headers = new Headers();
	if (token) headers.set('Authorization', `Bearer ${token}`);
	const res = await fetch(`${getApiBase()}/api/uploads`, { method: 'POST', headers, body: fd });
	const data = await res.json().catch(() => ({}));
	if (!res.ok) throw new Error(data.message || data.error || `HTTP ${res.status}`);
	return data.url as string;
}

export async function downloadCsv(kind: 'trips' | 'fuel' | 'maintenance'): Promise<void> {
	const token = getToken();
	const headers = new Headers();
	if (token) headers.set('Authorization', `Bearer ${token}`);
	const res = await fetch(`${getApiBase()}/api/analytics/export.csv?kind=${kind}`, { headers });
	if (!res.ok) throw new Error(`HTTP ${res.status}`);
	const blob = await res.blob();
	const url = URL.createObjectURL(blob);
	const a = document.createElement('a');
	a.href = url;
	a.download = `fleetos-${kind}.csv`;
	a.click();
	URL.revokeObjectURL(url);
}
