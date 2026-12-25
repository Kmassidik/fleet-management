import { api, NetworkError, ApiError } from './api';

/**
 * Offline-first write queue for drivers on weak 4G.
 * Writes that fail with no connection are stored and replayed in order.
 */
interface Job {
	id: string;
	path: string;
	body: unknown;
	label: string;
	at: number;
}

const KEY = 'driver_queue';

function load(): Job[] {
	try {
		return JSON.parse(localStorage.getItem(KEY) || '[]');
	} catch {
		return [];
	}
}

export const queue = $state({
	jobs: load(),
	syncing: false,
	lastError: ''
});

function persist() {
	localStorage.setItem(KEY, JSON.stringify(queue.jobs));
}

const newId = () =>
	typeof crypto !== 'undefined' && 'randomUUID' in crypto
		? crypto.randomUUID()
		: `${Date.now()}-${Math.random().toString(36).slice(2)}`;

export async function send(path: string, body: unknown, label: string): Promise<'sent' | 'queued'> {
	try {
		await api(path, { method: 'POST', body: JSON.stringify(body) });
		return 'sent';
	} catch (e) {
		if (e instanceof NetworkError) {
			queue.jobs.push({ id: newId(), path, body, label, at: Date.now() });
			persist();
			return 'queued';
		}
		throw e;
	}
}

/** Replays queued jobs in order. Stops at the first network failure. */
export async function flush(): Promise<number> {
	if (queue.syncing || queue.jobs.length === 0) return 0;
	queue.syncing = true;
	let sent = 0;
	try {
		while (queue.jobs.length > 0) {
			const job = queue.jobs[0];
			try {
				await api(job.path, { method: 'POST', body: JSON.stringify(job.body) });
				sent++;
			} catch (e) {
				if (e instanceof NetworkError) break;
				// Server rejected it (e.g. trip already completed) — drop it and tell the driver.
				queue.lastError = `${job.label}: ${e instanceof ApiError ? e.message : 'error'}`;
			}
			queue.jobs.shift();
			persist();
		}
	} finally {
		queue.syncing = false;
	}
	return sent;
}
