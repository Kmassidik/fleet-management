<script lang="ts">
	import Icon from '$lib/components/Icon.svelte';
	import Tabs from '$lib/components/Tabs.svelte';
	import Gauge from '$lib/components/Gauge.svelte';
	import Empty from '$lib/components/Empty.svelte';
	import StatCard from '$lib/components/StatCard.svelte';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import SectionHead from '$lib/components/SectionHead.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import { fleet, refreshAll, driverOf } from '$lib/stores/fleet.svelte';
	import { apiRequest } from '$lib/api/client';
	import { param } from '$lib/router.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import {
		formatRp,
		formatNum,
		formatDate,
		formatDateTime,
		typeLabel,
		fuelLabel,
		vehicleDocs
	} from '$lib/format';

	const id = $derived(param('id'));
	const v = $derived(fleet.vehicles.find((x) => x.id === id));
	let tab = $state('live');
	let fuel = $state<any[]>([]);
	let service = $state<any[]>([]);

	const trips = $derived(fleet.trips.filter((tr) => tr.vehicle_id === id));
	const done = $derived(trips.filter((tr) => tr.status === 'completed'));
	const distance = $derived(done.reduce((s, tr) => s + (tr.distance_km ?? 0), 0));
	const fuelRp = $derived(fuel.reduce((s, f) => s + (f.total_cost_rp ?? 0), 0));
	const liters = $derived(fuel.reduce((s, f) => s + (f.liters ?? 0), 0));
	const kmpl = $derived(distance > 0 && liters > 0 ? formatNum(distance / liters, 1) : '—');
	const rpkm = $derived(distance > 0 ? formatRp(fuelRp / distance) : '—');
	const driver = $derived(fleet.drivers.find((d) => d.assigned_vehicle_id === id));
	const docs = $derived(v ? vehicleDocs(v) : []);
	const tabs = $derived([
		{ id: 'live', label: t('detail.live') },
		{ id: 'trips', label: `${t('detail.trips')} (${trips.length})` },
		{ id: 'maintenance', label: `${t('detail.maintenance')} (${service.length})` },
		{ id: 'fuel', label: `${t('detail.fuel')} (${fuel.length})` },
		{ id: 'documents', label: t('detail.documents') }
	]);

	async function loadExtra(vid: string) {
		const [f, m] = await Promise.all([
			apiRequest<{ fuel_logs: any[] }>(`/api/fuel?vehicle_id=${vid}&limit=100`).catch(() => null),
			apiRequest<{ service_logs: any[] }>(`/api/maintenance?vehicle_id=${vid}&limit=100`).catch(() => null)
		]);
		fuel = f?.fuel_logs ?? [];
		service = m?.service_logs ?? [];
	}

	$effect(() => {
		if (id) loadExtra(id);
	});

	async function checkAgain() {
		await refreshAll();
		if (id) await loadExtra(id);
	}

	const docTone = (lvl: string | null) => (lvl === 'expired' ? 'danger' : lvl === 'due_soon' ? 'warn' : 'ok');
</script>

{#if !v}
	<PageHeader
		title={fleet.loading ? t('common.loading') : t('vehicles.notFound')}
		crumbs={[{ label: t('nav.overview'), href: '#/overview' }, { label: t('nav.vehicles'), href: '#/vehicles' }]}
	/>
{:else}
	<PageHeader
		title={v.plate_number}
		bordered={false}
		crumbs={[
			{ label: t('nav.overview'), href: '#/overview' },
			{ label: t('nav.vehicles'), href: '#/vehicles' },
			{ label: v.plate_number }
		]}
	>
		{#snippet badge()}<StatusBadge status={v.status} />{/snippet}
		{#snippet actions()}
			<button type="button" class="btn" onclick={checkAgain} disabled={fleet.loading}>{t('common.refresh')}</button>
			<a class="btn" href="#/costs?new=1&vehicle={v.id}">{t('detail.logFuel')}</a>
			<a class="btn" href="#/maintenance?new=1&vehicle={v.id}">{t('detail.logService')}</a>
			{#if v.status === 'available'}
				<a class="btn btn-primary" href="#/trips?new=1&vehicle={v.id}"><Icon name="plus" size={16} />{t('detail.createTrip')}</a>
			{:else}
				<button type="button" class="btn btn-primary" disabled><Icon name="plus" size={16} />{t('detail.createTrip')}</button>
			{/if}
		{/snippet}
	</PageHeader>

	<Tabs {tabs} active={tab} onchange={(next) => (tab = next)} />

	<div class="page">
		{#if tab === 'live'}
			<SectionHead title={t('overview.rightNow')}>
				<span class="tabular-nums">{t('vehicles.odometer')} {formatNum(v.odometer_km)} km</span>
			</SectionHead>

			<div class="strip">
				<span class="badge badge-mute">{typeLabel(v.vehicle_type)}</span>
				<span>{v.brand} {v.model} · {v.year}</span>
				<span class="text-mute" aria-hidden="true">·</span>
				<span class="text-mute">{t('detail.driver')}: {driver?.full_name ?? t('detail.noDriver')}</span>
			</div>

			<div class="grid grid-cols-2 gap-4 md:grid-cols-3 xl:grid-cols-6">
				<StatCard label={t('vehicles.odometer')} value="{formatNum(v.odometer_km)} km" />
				<StatCard label={t('detail.tripsDone')} value={formatNum(done.length)} sub="{trips.length} total" />
				<StatCard label={t('detail.distance')} value="{formatNum(distance)} km" />
				<StatCard label={t('detail.fuelSpent')} value={formatRp(fuelRp)} sub="{formatNum(liters, 1)} L" />
				<StatCard label={t('detail.kmpl')} value={kmpl} />
				<StatCard label={t('detail.rpkm')} value={rpkm} />
			</div>

			<SectionHead title={t('detail.documents')} />
			<div class="grid grid-cols-2 gap-4 lg:grid-cols-4">
				{#each docs as d (d.key)}
					<Gauge
						label={t(d.key)}
						pct={d.days === null || d.days < 0 ? 0 : (d.days / d.span) * 100}
						value={d.days === null ? '—' : `${d.days}`}
						sub={d.date ? `${t('common.daysLeft')} · ${formatDate(d.date)}` : t('detail.notSet')}
						tone={docTone(d.level)}
					/>
				{/each}
			</div>
		{:else if tab === 'trips'}
			<section class="card min-w-0">
				{#if trips.length === 0}
					<Empty />
				{:else}
					<div class="table-wrap scroll">
						<table class="table">
							<thead>
								<tr>
									<th>{t('trips.route')}</th>
									<th>{t('trips.driver')}</th>
									<th>{t('trips.departure')}</th>
									<th>{t('trips.distance')}</th>
									<th>{t('common.status')}</th>
								</tr>
							</thead>
							<tbody>
								{#each trips as tr (tr.id)}
									<tr>
										<td class="cell-trunc">{tr.origin} → {tr.destination}</td>
										<td class="cell-trunc">{driverOf(tr.driver_id)}</td>
										<td class="tabular-nums">{formatDateTime(tr.scheduled_departure)}</td>
										<td class="tabular-nums">{tr.distance_km != null ? `${formatNum(tr.distance_km)} km` : '—'}</td>
										<td><StatusBadge status={tr.status} /></td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</section>
		{:else if tab === 'maintenance'}
			<section class="card min-w-0">
				{#if service.length === 0}
					<Empty />
				{:else}
					<div class="table-wrap scroll">
						<table class="table">
							<thead>
								<tr>
									<th>{t('mnt.date')}</th>
									<th>{t('mnt.workshop')}</th>
									<th>{t('mnt.type')}</th>
									<th>{t('vehicles.odometer')}</th>
									<th class="text-right">{t('mnt.cost')}</th>
								</tr>
							</thead>
							<tbody>
								{#each service as s (s.id)}
									<tr>
										<td class="tabular-nums">{formatDate(s.service_date)}</td>
										<td class="cell-trunc">{s.workshop_name}</td>
										<td>{t(`svc.${s.service_type}`)}</td>
										<td class="tabular-nums">{formatNum(s.odometer_km)} km</td>
										<td class="text-right font-bold tabular-nums">{formatRp(s.cost_rp)}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</section>
		{:else if tab === 'fuel'}
			<section class="card min-w-0">
				{#if fuel.length === 0}
					<Empty />
				{:else}
					<div class="table-wrap scroll">
						<table class="table">
							<thead>
								<tr>
									<th>{t('costs.date')}</th>
									<th>{t('costs.fuelType')}</th>
									<th>{t('costs.liters')}</th>
									<th>{t('vehicles.odometer')}</th>
									<th class="text-right">{t('costs.totalCost')}</th>
								</tr>
							</thead>
							<tbody>
								{#each fuel as f (f.id)}
									<tr>
										<td class="tabular-nums">{formatDateTime(f.logged_at)}</td>
										<td>{fuelLabel(f.fuel_type)}</td>
										<td class="tabular-nums">{formatNum(f.liters, 2)} L</td>
										<td class="tabular-nums">{formatNum(f.odometer_km)} km</td>
										<td class="text-right font-bold tabular-nums">{formatRp(f.total_cost_rp)}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</section>
		{:else}
			<section class="card min-w-0">
				<div class="table-wrap">
					<table class="table">
						<thead>
							<tr>
								<th>{t('comp.document')}</th>
								<th>{t('comp.expiry')}</th>
								<th>{t('comp.daysLeft')}</th>
								<th>{t('common.status')}</th>
							</tr>
						</thead>
						<tbody>
							{#each docs as d (d.key)}
								<tr>
									<td>{t(d.key)}</td>
									<td class="tabular-nums">{d.date ? formatDate(d.date) : t('detail.notSet')}</td>
									<td class="tabular-nums">{d.days ?? '—'}</td>
									<td>{#if d.level}<StatusBadge status={d.level} />{:else}<span class="text-mute">—</span>{/if}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</section>
		{/if}
	</div>
{/if}
