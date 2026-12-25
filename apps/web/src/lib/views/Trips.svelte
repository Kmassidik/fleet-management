<script lang="ts">
	import Icon from '$lib/components/Icon.svelte';
	import Field from '$lib/components/Field.svelte';
	import Pager from '$lib/components/Pager.svelte';
	import Empty from '$lib/components/Empty.svelte';
	import Drawer from '$lib/components/Drawer.svelte';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import { fleet, refreshAll, plateOf, driverOf } from '$lib/stores/fleet.svelte';
	import { notify } from '$lib/stores/toast.svelte';
	import { apiRequest } from '$lib/api/client';
	import { param, navigate } from '$lib/router.svelte';
	import { t, tf } from '$lib/i18n/index.svelte';
	import { formatNum, formatDateTime, nowLocalInput } from '$lib/format';

	const PAGE = 20;
	const FILTERS = ['', 'scheduled', 'in_progress', 'completed', 'cancelled'];

	let filter = $state('');
	let q = $state('');
	let page = $state(1);

	const countOf = (s: string) => (s ? fleet.trips.filter((tr) => tr.status === s).length : fleet.trips.length);
	const rows = $derived(
		fleet.trips.filter((tr) => {
			const s = q.trim().toLowerCase();
			const hay = `${tr.origin} ${tr.destination} ${plateOf(tr.vehicle_id)} ${driverOf(tr.driver_id)}`.toLowerCase();
			return (!filter || tr.status === filter) && (!s || hay.includes(s));
		})
	);
	const paged = $derived(rows.slice((page - 1) * PAGE, page * PAGE));
	$effect(() => {
		void [q, filter];
		page = 1;
	});

	const freeVehicles = $derived(fleet.vehicles.filter((v) => v.status === 'available'));
	const freeDrivers = $derived(fleet.drivers.filter((d) => d.status === 'available'));

	// ── New trip drawer ────────────────────────────────
	const blank = () => ({
		vehicle_id: param('vehicle') ?? '',
		driver_id: '',
		origin: '',
		destination: '',
		cargo_notes: '',
		departure: nowLocalInput()
	});
	let form = $state(blank());
	let open = $state(false);
	let saving = $state(false);
	let formError = $state('');

	$effect(() => {
		if (param('new') === '1') {
			form = blank();
			open = true;
		}
	});

	function openNew() {
		form = blank();
		open = true;
	}

	function close() {
		open = false;
		formError = '';
		if (param('new')) navigate('/trips');
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		formError = '';
		try {
			await apiRequest('/api/trips', {
				method: 'POST',
				body: JSON.stringify({
					vehicle_id: form.vehicle_id,
					driver_id: form.driver_id,
					origin: form.origin,
					destination: form.destination,
					cargo_notes: form.cargo_notes,
					scheduled_departure: new Date(form.departure).toISOString()
				})
			});
			notify(t('trips.saved'));
			close();
			await refreshAll();
		} catch (err) {
			formError = (err as Error).message;
		} finally {
			saving = false;
		}
	}

	// ── Start / complete (odometer) drawer ─────────────
	let odo = $state<{ trip: any; mode: 'start' | 'complete' } | null>(null);
	let odoValue = $state(0);
	let odoBusy = $state(false);
	let odoError = $state('');

	function openOdo(trip: any, mode: 'start' | 'complete') {
		odoError = '';
		odoValue =
			mode === 'start'
				? (fleet.vehicles.find((v) => v.id === trip.vehicle_id)?.odometer_km ?? 0)
				: (trip.start_odometer_km ?? 0);
		odo = { trip, mode };
	}

	async function submitOdo(e: SubmitEvent) {
		e.preventDefault();
		if (!odo) return;
		odoBusy = true;
		odoError = '';
		try {
			await apiRequest(`/api/trips/${odo.trip.id}/${odo.mode}`, {
				method: 'POST',
				body: JSON.stringify({ odometer_km: Number(odoValue) })
			});
			notify(t(odo.mode === 'start' ? 'trips.started' : 'trips.completed'));
			odo = null;
			await refreshAll();
		} catch (err) {
			odoError = (err as Error).message;
		} finally {
			odoBusy = false;
		}
	}

	let confirmId = $state<string | null>(null);
	async function cancelTrip(trip: any) {
		if (confirmId !== trip.id) {
			confirmId = trip.id;
			return;
		}
		try {
			await apiRequest(`/api/trips/${trip.id}/cancel`, { method: 'POST' });
			notify(t('trips.cancelled'));
			confirmId = null;
			await refreshAll();
		} catch (err) {
			notify((err as Error).message, 'err');
		}
	}
</script>

<PageHeader title={t('nav.trips')} crumbs={[{ label: t('nav.overview'), href: '#/overview' }, { label: t('nav.trips') }]}>
	{#snippet actions()}
		<button type="button" class="btn btn-primary" onclick={openNew}><Icon name="plus" size={16} />{t('trips.new')}</button>
	{/snippet}
</PageHeader>

<div class="page">
	<div class="seg" role="tablist" aria-label={t('common.status')}>
		{#each FILTERS as f (f)}
			<button
				type="button"
				role="tab"
				aria-selected={filter === f}
				class="seg-btn {filter === f ? 'seg-btn-active' : ''}"
				onclick={() => (filter = f)}
			>
				{f ? t(`st.${f}`) : t('common.all')}
				<span class="text-mute tabular-nums">{countOf(f)}</span>
			</button>
		{/each}
	</div>

	<section class="card min-w-0">
		<div class="toolbar">
			<label class="search">
				<Icon name="search" size={16} class="text-mute" />
				<input type="search" bind:value={q} placeholder={t('trips.searchPh')} aria-label={t('common.search')} />
			</label>
		</div>

		{#if paged.length === 0}
			<Empty />
		{:else}
			<div class="table-wrap scroll">
				<table class="table">
					<thead>
						<tr>
							<th>{t('trips.route')}</th>
							<th>{t('trips.vehicle')}</th>
							<th>{t('trips.driver')}</th>
							<th>{t('trips.departure')}</th>
							<th>{t('trips.distance')}</th>
							<th>{t('common.status')}</th>
							<th class="text-right">{t('common.actions')}</th>
						</tr>
					</thead>
					<tbody>
						{#each paged as tr (tr.id)}
							<tr>
								<td class="cell-trunc" title="{tr.origin} → {tr.destination}">{tr.origin} → {tr.destination}</td>
								<td><a class="link" href="#/vehicles/details?id={tr.vehicle_id}">{plateOf(tr.vehicle_id)}</a></td>
								<td class="cell-trunc">{driverOf(tr.driver_id)}</td>
								<td class="tabular-nums">{formatDateTime(tr.scheduled_departure)}</td>
								<td class="tabular-nums">{tr.distance_km != null ? `${formatNum(tr.distance_km)} km` : '—'}</td>
								<td><StatusBadge status={tr.status} /></td>
								<td>
									<div class="flex justify-end gap-2">
										{#if tr.status === 'scheduled'}
											<button type="button" class="btn btn-sm" onclick={() => openOdo(tr, 'start')}>{t('trips.start')}</button>
										{/if}
										{#if tr.status === 'in_progress'}
											<button type="button" class="btn btn-sm btn-primary" onclick={() => openOdo(tr, 'complete')}>
												{t('trips.complete')}
											</button>
										{/if}
										{#if tr.status === 'scheduled' || tr.status === 'in_progress'}
											<button type="button" class="btn btn-sm btn-danger" onclick={() => cancelTrip(tr)}>
												{confirmId === tr.id ? t('trips.confirm') : t('trips.cancelTrip')}
											</button>
										{/if}
									</div>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Pager {page} pageSize={PAGE} total={rows.length} onchange={(p) => (page = p)} />
		{/if}
	</section>
</div>

<Drawer {open} title={t('trips.new')} onclose={close}>
	<form id="trip-form" class="flex flex-col gap-4" onsubmit={save}>
		{#if formError}<div class="alert-danger" role="alert">{formError}</div>{/if}
		<Field label={t('trips.vehicle')} id="t-veh">
			<select id="t-veh" class="input" required bind:value={form.vehicle_id}>
				<option value="" disabled>{t('trips.pick')}</option>
				{#each freeVehicles as v (v.id)}<option value={v.id}>{v.plate_number} · {v.brand} {v.model}</option>{/each}
			</select>
		</Field>
		<Field label={t('trips.driver')} id="t-drv">
			<select id="t-drv" class="input" required bind:value={form.driver_id}>
				<option value="" disabled>{t('trips.pick')}</option>
				{#each freeDrivers as d (d.id)}<option value={d.id}>{d.full_name}</option>{/each}
			</select>
		</Field>
		<div class="grid grid-cols-2 gap-4">
			<Field label={t('trips.origin')} id="t-from">
				<input id="t-from" class="input" required bind:value={form.origin} placeholder="Cikarang" />
			</Field>
			<Field label={t('trips.destination')} id="t-to">
				<input id="t-to" class="input" required bind:value={form.destination} placeholder="Surabaya" />
			</Field>
		</div>
		<Field label={t('trips.departure')} id="t-dep">
			<input id="t-dep" class="input" type="datetime-local" required bind:value={form.departure} />
		</Field>
		<Field label="{t('trips.cargo')} ({t('common.optional')})" id="t-cargo">
			<textarea id="t-cargo" class="input" bind:value={form.cargo_notes}></textarea>
		</Field>
	</form>
	{#snippet footer()}
		<button type="button" class="btn" onclick={close}>{t('common.cancel')}</button>
		<button type="submit" form="trip-form" class="btn btn-primary" disabled={saving}>
			{saving ? t('common.saving') : t('common.save')}
		</button>
	{/snippet}
</Drawer>

<Drawer
	open={odo !== null}
	title={odo?.mode === 'complete' ? t('trips.complete') : t('trips.start')}
	onclose={() => (odo = null)}
>
	{#if odo}
		<form id="odo-form" class="flex flex-col gap-4" onsubmit={submitOdo}>
			{#if odoError}<div class="alert-danger" role="alert">{odoError}</div>{/if}
			<div class="strip">
				<span class="font-bold">{plateOf(odo.trip.vehicle_id)}</span>
				<span class="text-mute">{odo.trip.origin} → {odo.trip.destination}</span>
			</div>
			<Field label="{odo.mode === 'start' ? t('trips.startOdo') : t('trips.endOdo')} (km)" id="o-km">
				<input id="o-km" class="input" type="number" min="0" required bind:value={odoValue} />
			</Field>
			{#if odo.mode === 'complete'}
				<p class="text-[13px] text-mute tabular-nums">
					{tf('trips.distancePreview', { km: formatNum(Math.max(0, odoValue - (odo.trip.start_odometer_km ?? 0))) })}
				</p>
			{/if}
		</form>
	{/if}
	{#snippet footer()}
		<button type="button" class="btn" onclick={() => (odo = null)}>{t('common.cancel')}</button>
		<button type="submit" form="odo-form" class="btn btn-primary" disabled={odoBusy}>
			{odoBusy ? t('common.saving') : t('common.save')}
		</button>
	{/snippet}
</Drawer>
