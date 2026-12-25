<script lang="ts">
	import Icon from './Icon.svelte';
	import type { IconName } from './icons';
	import { route, param } from '$lib/router.svelte';
	import { session } from '$lib/stores/session.svelte';
	import { fleet } from '$lib/stores/fleet.svelte';
	import { t, i18n, toggleLocale } from '$lib/i18n/index.svelte';

	let {
		open,
		onclose,
		onlogout
	}: { open: boolean; onclose: () => void; onlogout: () => void } = $props();

	const isAdmin = $derived(session.user?.role === 'admin');
	const inVehicles = $derived(route.path.startsWith('/vehicles'));
	const addingVehicle = $derived(route.path === '/vehicles' && param('new') === '1');
	const alerts = $derived(
		(fleet.compliance?.summary?.expired ?? 0) + (fleet.compliance?.summary?.due_soon ?? 0)
	);
	let vehiclesOpen = $state(true);
	const is = (p: string) => route.path === p;
</script>

{#snippet item(label: string, icon: IconName, href: string, active: boolean, extra?: string, extraClass?: string)}
	<a {href} class="nav-item {active ? 'nav-item-active' : ''}" aria-current={active ? 'page' : undefined}>
		<Icon name={icon} class={active ? 'text-ink' : 'text-mute'} />
		<span class="min-w-0 flex-1 truncate">{label}</span>
		{#if extra}<span class="badge {extraClass ?? 'badge-mute'}">{extra}</span>{/if}
	</a>
{/snippet}

{#if open}
	<button
		type="button"
		class="fixed inset-0 z-30 bg-ink/30 md:hidden"
		aria-label={t('nav.closeMenu')}
		onclick={onclose}
	></button>
{/if}

<aside
	class="fixed inset-y-0 left-0 z-40 flex w-72 shrink-0 flex-col border-r border-line bg-white transition-transform duration-200 md:sticky md:top-11 md:z-0 md:h-[calc(100vh-44px)] md:translate-x-0 {open
		? 'translate-x-0'
		: '-translate-x-full'}"
	aria-label="Sidebar"
>
	<div class="flex min-h-[84px] items-center justify-between border-b border-line pr-2 pl-6">
		<a href="#/overview" class="flex min-h-[44px] items-center gap-3">
			<span class="flex h-8 w-8 items-center justify-center border border-line bg-brand-soft text-brand-strong">
				<Icon name="truck" size={18} />
			</span>
			<span class="text-sm font-bold tracking-[0.2em]">FLEETOS</span>
		</a>
		<button type="button" class="icon-btn md:hidden" aria-label={t('nav.closeMenu')} onclick={onclose}>
			<Icon name="x" />
		</button>
	</div>

	<nav class="flex-1 overflow-y-auto pb-6">
		<div class="nav-section">{t('nav.operator')}</div>
		{@render item(t('nav.overview'), 'grid', '#/overview', is('/overview'))}
		{@render item(
			t('nav.alerts'),
			'pulse',
			'#/compliance',
			is('/compliance'),
			alerts > 0 ? String(alerts) : undefined,
			'badge-danger'
		)}

		<div class="nav-section">{t('nav.fleet')}</div>
		<button
			type="button"
			class="nav-item w-full {inVehicles ? 'nav-item-active' : ''}"
			aria-expanded={vehiclesOpen}
			onclick={() => (vehiclesOpen = !vehiclesOpen)}
		>
			<Icon name="truck" class={inVehicles ? 'text-ink' : 'text-mute'} />
			<span class="flex-1 text-left">{t('nav.vehicles')}</span>
			<Icon name="chevron" size={16} class="text-mute transition-transform {vehiclesOpen ? 'rotate-180' : ''}" />
		</button>
		{#if vehiclesOpen}
			<div class="pb-2">
				<a href="#/vehicles" class="nav-sub {inVehicles && !addingVehicle ? 'nav-sub-active' : ''}">
					{t('nav.vehicleList')}
				</a>
				<a href="#/vehicles?new=1" class="nav-sub {addingVehicle ? 'nav-sub-active' : ''}">
					{t('nav.addVehicle')}
				</a>
			</div>
		{/if}
		{@render item(t('nav.drivers'), 'user', '#/drivers', is('/drivers'))}
		{@render item(t('nav.trips'), 'route', '#/trips', is('/trips'))}
		{@render item(t('nav.iot'), 'radio', '#/iot', is('/iot'), t('common.soon'), 'badge-warn')}

		<div class="nav-section">{t('nav.costs')}</div>
		{@render item(t('nav.fuelCosts'), 'fuel', '#/costs', is('/costs'))}
		{@render item(t('nav.maintenance'), 'wrench', '#/maintenance', is('/maintenance'))}

		{#if isAdmin}
			<div class="nav-section">{t('nav.admin')}</div>
			{@render item(t('nav.users'), 'users', '#/users', is('/users'))}
			{@render item(t('nav.audit'), 'file', '#/audit', is('/audit'))}
		{/if}
	</nav>

	<div class="border-t border-line px-6 py-4">
		<div class="flex items-center justify-between gap-3">
			<span class="min-w-0 truncate text-sm">{session.user?.full_name}</span>
			<span
				class="text-xs font-bold tracking-[0.12em] uppercase {fleet.health === 'offline'
					? 'text-danger'
					: 'text-brand-strong'}"
			>
				{t(fleet.health === 'offline' ? 'st.offline' : 'st.online')}
			</span>
		</div>
		<div class="mt-1 flex items-center justify-between">
			<button
				type="button"
				class="min-h-[44px] text-xs tracking-[0.18em] text-mute uppercase hover:text-ink"
				onclick={onlogout}
			>
				{t('common.signOut')}
			</button>
			<button type="button" class="btn btn-sm" onclick={toggleLocale} aria-label="Language">
				{i18n.locale === 'id' ? 'ID' : 'EN'}
			</button>
		</div>
	</div>
</aside>
