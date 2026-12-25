<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '$lib/components/Icon.svelte';
	import Sidebar from '$lib/components/Sidebar.svelte';
	import Toast from '$lib/components/Toast.svelte';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import Login from '$lib/views/Login.svelte';
	import Overview from '$lib/views/Overview.svelte';
	import VehicleList from '$lib/views/VehicleList.svelte';
	import VehicleDetail from '$lib/views/VehicleDetail.svelte';
	import Drivers from '$lib/views/Drivers.svelte';
	import Trips from '$lib/views/Trips.svelte';
	import Compliance from '$lib/views/Compliance.svelte';
	import Costs from '$lib/views/Costs.svelte';
	import Maintenance from '$lib/views/Maintenance.svelte';
	import Users from '$lib/views/Users.svelte';
	import Audit from '$lib/views/Audit.svelte';
	import Iot from '$lib/views/Iot.svelte';
	import { route, initRouter, navigate } from '$lib/router.svelte';
	import { session } from '$lib/stores/session.svelte';
	import { fleet, refreshAll, resetFleet } from '$lib/stores/fleet.svelte';
	import { apiRequest, getApiBase, getToken, setToken, type AuthUser } from '$lib/api/client';
	import { t } from '$lib/i18n/index.svelte';

	let navOpen = $state(false);
	const isAdmin = $derived(session.user?.role === 'admin');
	const alertCount = $derived(
		(fleet.compliance?.summary?.expired ?? 0) + (fleet.compliance?.summary?.due_soon ?? 0)
	);

	let es: EventSource | null = null;

	function connectStream() {
		es?.close();
		const tok = getToken();
		if (!tok) return;
		es = new EventSource(`${getApiBase()}/api/live/stream?token=${encodeURIComponent(tok)}`);
		es.onmessage = () => refreshAll();
	}

	async function signedIn(user: AuthUser) {
		session.user = user;
		await refreshAll();
		connectStream();
	}

	function logout() {
		es?.close();
		es = null;
		setToken(null);
		session.user = null;
		resetFleet();
		navigate('/overview');
	}

	onMount(() => {
		const stop = initRouter();
		(async () => {
			if (getToken()) {
				try {
					const r = await apiRequest<{ user: AuthUser }>('/api/auth/me');
					await signedIn(r.user);
				} catch {
					setToken(null);
				}
			}
			session.ready = true;
		})();
		const timer = setInterval(() => {
			if (session.user && document.visibilityState === 'visible') refreshAll();
		}, 30_000);
		return () => {
			es?.close();
			stop();
			clearInterval(timer);
		};
	});

	// Close the mobile drawer on every navigation.
	$effect(() => {
		void route.path;
		void route.query;
		navOpen = false;
	});
</script>

{#if !session.ready}
	<div class="flex min-h-screen items-center justify-center text-[13px] text-mute">
		{t('common.loading')}
	</div>
{:else if !session.user}
	<Login onsuccess={signedIn} />
{:else if session.user.role === 'driver'}
	<div class="flex min-h-screen flex-col bg-panel">
		<div class="banner">FLEETOS · CONTROL PANEL</div>
		<div class="flex flex-1 items-center justify-center p-4">
			<div class="card w-full max-w-sm p-6">
				<p class="text-sm">{t('login.driverBlocked')}</p>
				<button type="button" class="btn mt-4 w-full" onclick={logout}>{t('common.signOut')}</button>
			</div>
		</div>
	</div>
{:else}
	<div class="min-h-screen bg-white">
		<div class="banner sticky top-0 z-30 justify-between px-1 md:px-3">
			<button
				type="button"
				class="icon-btn md:invisible"
				aria-label={t('nav.openMenu')}
				onclick={() => (navOpen = true)}
			>
				<Icon name="menu" />
			</button>
			<span class="truncate">FLEETOS · CONTROL PANEL</span>
			<a href="#/compliance" class="icon-btn relative" aria-label={t('nav.notifications')}>
				<Icon name="bell" />
				{#if alertCount > 0}
					<span
						class="absolute top-1 right-0 min-w-5 rounded-full bg-danger px-1 text-center text-[11px] leading-5 font-bold tracking-normal text-white"
					>
						{alertCount > 99 ? '99+' : alertCount}
					</span>
				{/if}
			</a>
		</div>

		<div class="flex">
			<Sidebar open={navOpen} onclose={() => (navOpen = false)} onlogout={logout} />

			<main class="min-w-0 flex-1">
				{#if route.path === '/overview' || route.path === '/'}
					<Overview />
				{:else if route.path === '/vehicles'}
					<VehicleList />
				{:else if route.path === '/vehicles/details'}
					<VehicleDetail />
				{:else if route.path === '/drivers'}
					<Drivers />
				{:else if route.path === '/trips'}
					<Trips />
				{:else if route.path === '/compliance'}
					<Compliance />
				{:else if route.path === '/costs'}
					<Costs />
				{:else if route.path === '/maintenance'}
					<Maintenance />
				{:else if route.path === '/iot'}
					<Iot />
				{:else if route.path === '/users' || route.path === '/audit'}
					{#if isAdmin}
						{#if route.path === '/users'}<Users />{:else}<Audit />{/if}
					{:else}
						<PageHeader title={t('nav.admin')} crumbs={[{ label: t('nav.overview'), href: '#/overview' }]} />
						<p class="page text-[13px] text-mute">{t('common.adminOnly')}</p>
					{/if}
				{:else}
					<PageHeader title="404" crumbs={[{ label: t('nav.overview'), href: '#/overview' }]} />
					<p class="page text-[13px] text-mute">{t('common.notFound')}</p>
				{/if}
			</main>
		</div>

		<Toast />
	</div>
{/if}
