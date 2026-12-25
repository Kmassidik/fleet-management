const KEY_BASE = 'driver_api_base';
const KEY_TOKEN = 'driver_token';

export const DEFAULT_BASE = 'http://192.168.100.36:8080';

export const getBase = () => localStorage.getItem(KEY_BASE) || DEFAULT_BASE;
export const setBase = (v: string) => localStorage.setItem(KEY_BASE, v.trim().replace(/\/+$/, ''));
export const getToken = () => localStorage.getItem(KEY_TOKEN);
export const setToken = (v: string | null) =>
	v ? localStorage.setItem(KEY_TOKEN, v) : localStorage.removeItem(KEY_TOKEN);

/** No connection / timeout — safe to queue and retry later. */
export class NetworkError extends Error {}

/** Server answered with an error — do not retry blindly. */
export class ApiError extends Error {
	constructor(
		message: string,
		public status: number
	) {
		super(message);
	}
}

export interface AuthUser {
	id: string;
	email: string;
	full_name: string;
	role: 'admin' | 'dispatcher' | 'driver';
}

export async function api<T>(path: string, init: RequestInit = {}): Promise<T> {
	const headers = new Headers(init.headers);
	headers.set('Content-Type', 'application/json');
	const token = getToken();
	if (token) headers.set('Authorization', `Bearer ${token}`);

	const ctrl = new AbortController();
	const timer = setTimeout(() => ctrl.abort(), 15_000);
	let res: Response;
	try {
		res = await fetch(`${getBase()}${path}`, { ...init, headers, signal: ctrl.signal });
	} catch {
		throw new NetworkError('offline');
	} finally {
		clearTimeout(timer);
	}

	const data = await res.json().catch(() => ({}));
	if (!res.ok) throw new ApiError(data.message || data.error || `HTTP ${res.status}`, res.status);
	return data as T;
}

export async function uploadReceipt(file: File): Promise<string> {
	const fd = new FormData();
	fd.append('file', file);
	const headers = new Headers();
	const token = getToken();
	if (token) headers.set('Authorization', `Bearer ${token}`);
	let res: Response;
	try {
		res = await fetch(`${getBase()}/api/uploads`, { method: 'POST', headers, body: fd });
	} catch {
		throw new NetworkError('offline');
	}
	const data = await res.json().catch(() => ({}));
	if (!res.ok) throw new ApiError(data.message || data.error || `HTTP ${res.status}`, res.status);
	return data.url as string;
}
