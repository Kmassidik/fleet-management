export const route = $state({ path: '/overview', query: '' });

function sync() {
	const raw = location.hash.replace(/^#/, '') || '/overview';
	const [path, query = ''] = raw.split('?');
	route.path = path || '/overview';
	route.query = query;
}

export function initRouter(): () => void {
	sync();
	window.addEventListener('hashchange', sync);
	return () => window.removeEventListener('hashchange', sync);
}

export function param(name: string): string | null {
	return new URLSearchParams(route.query).get(name);
}

export function navigate(hash: string): void {
	location.hash = hash;
}
