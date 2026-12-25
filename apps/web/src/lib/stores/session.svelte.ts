import type { AuthUser } from '$lib/api/client';

export const session = $state({
	ready: false,
	user: null as AuthUser | null
});
