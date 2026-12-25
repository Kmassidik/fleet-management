<script lang="ts">
	import Icon from '$lib/components/Icon.svelte';
	import Gauge from '$lib/components/Gauge.svelte';
	import StatCard from '$lib/components/StatCard.svelte';
	import CostBar from '$lib/components/CostBar.svelte';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import SectionHead from '$lib/components/SectionHead.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import Empty from '$lib/components/Empty.svelte';
	import { fleet, refreshAll, plateOf, driverOf } from '$lib/stores/fleet.svelte';
	import { formatRp, formatNum, formatDate, formatDateTime, formatTime } from '$lib/format';
	import { t, tf } from '$lib/i18n/index.svelte';

	const pct = (n: number, d: number) => (d > 0 ? Math.round((n / d) * 100) : 0);

	const s = $derived(
		fleet.board?.summary ?? { total_vehicles: 0, available: 0, on_trip: 0, maintenance: 0, active_trips: 0 }
	);
	const total = $derived(s.total_vehicles ?? 0);
	const comp = $derived(fleet.compliance?.summary ?? { expired: 0, due_soon: 0, valid: 0 });
	const compTotal = $derived(comp.expired + comp.due_soon + comp.valid);
	const onDuty = $derived(fleet.drivers.filter((d) => d.status === 'on_duty').length);
	const kmpl = $derived(Number(fleet.analytics?.efficiency?.km_per_liter ?? 0));
	const a = $derived(fleet.analytics);
	const attention = $derived(
		(fleet.compliance?.alerts ?? []).filter((x: any) => x.level !== 'valid').slice(0, 8)
	);
	const active = $derived((fleet.board?.active_trips ?? []).slice(0, 8));
</script>

<PageHeader title={t('nav.overview')} crumbs={[{ label: 'FleetOS' }, { label: t('nav.overview') }]}>
	{#snippet actions()}
		<button type="button" class="btn" onclick={() => refreshAll()} disabled={fleet.loading}>
			{fleet.loading ? t('common.loading') : t('common.refresh')}
		</button>
		<a href="#/vehicles?new=1" class="btn">{t('vehicles.add')}</a>
		<a href="#/trips?new=1" class="btn btn-primary"><Icon name="plus" size={16} />{t('trips.new')}</a>
	{/snippet}
</PageHeader>

<div class="page">
	<SectionHead title={t('overview.rightNow')}>
		<span class="tabular-nums">{t('common.updated')} {formatTime(fleet.updatedAt)}</span>
		<span aria-hidden="true">·</span>
		<span>{t('common.autoRefresh')}</span>
	</SectionHead>

	<div class="strip">
		<Icon name="truck" size={16} class="text-mute" />
		<span class="font-bold tabular-nums">{formatNum(total)} {t('overview.vehicles')}</span>
		<span class="badge badge-mute">{formatNum(fleet.drivers.length)} {t('overview.drivers')}</span>
		<span class="text-mute">{tf('overview.stripComp', { e: comp.expired, d: comp.due_soon })}</span>
	</div>

	<div class="grid grid-cols-2 gap-4 md:grid-cols-3 xl:grid-cols-6">
		<Gauge
			label={t('overview.utilization')}
			pct={pct(s.on_trip, total)}
			value="{pct(s.on_trip, total)}%"
			sub="{s.on_trip} / {total} {t('overview.vehicles')}"
		/>
		<Gauge
			label={t('overview.available')}
			pct={pct(s.available, total)}
			value="{pct(s.available, total)}%"
			sub="{s.available} / {total} {t('overview.vehicles')}"
		/>
		<Gauge
			label={t('overview.workshop')}
			pct={pct(s.maintenance, total)}
			value="{pct(s.maintenance, total)}%"
			sub="{s.maintenance} / {total} {t('overview.vehicles')}"
			tone={pct(s.maintenance, total) > 15 ? 'warn' : 'ok'}
		/>
		<Gauge
			label={t('overview.docsOk')}
			pct={pct(comp.valid, compTotal)}
			value="{pct(comp.valid, compTotal)}%"
			sub="{comp.valid} / {compTotal} {t('overview.docs')}"
			tone={comp.expired > 0 ? 'danger' : comp.due_soon > 0 ? 'warn' : 'ok'}
		/>
		<Gauge
			label={t('overview.onDuty')}
			pct={pct(onDuty, fleet.drivers.length)}
			value="{pct(onDuty, fleet.drivers.length)}%"
			sub="{onDuty} / {fleet.drivers.length} {t('overview.drivers')}"
		/>
		<Gauge
			label={t('overview.efficiency')}
			pct={pct(kmpl, 12)}
			value="{formatNum(kmpl, 1)} km/L"
			sub={t('overview.target')}
			tone={kmpl > 0 && kmpl < 6 ? 'warn' : 'ok'}
		/>
	</div>

	<div class="grid gap-4 lg:grid-cols-3">
		<StatCard
			label={t('overview.activeTrips')}
			value={formatNum(s.active_trips)}
			sub={t('overview.activeTripsSub')}
			size="lg"
		/>
		<div class="card min-w-0 p-5 lg:col-span-2">
			<div class="label">{t('overview.costs')}</div>
			{#if a}
				<div class="mt-3 flex flex-wrap items-baseline gap-x-4 gap-y-1">
					<span class="text-2xl font-bold tabular-nums">{formatRp(a.total_cost_rp)}</span>
					<span class="text-[13px] text-mute tabular-nums">
						{formatNum(a.total_distance_km)} km · {formatRp(a.efficiency?.rp_per_km)}/km
					</span>
				</div>
				<div class="mt-4">
					<CostBar fuel={a.fuel_cost_rp} service={a.maintenance_cost_rp} tax={a.tax_kir_cost_rp} />
				</div>
			{:else}
				<p class="mt-3 text-[13px] text-mute">{t('common.noData')}</p>
			{/if}
		</div>
	</div>

	<div class="grid gap-4 xl:grid-cols-2">
		<section class="card min-w-0">
			<div class="card-head">
				<h3 class="label !text-ink">{t('overview.attention')}</h3>
				<a href="#/compliance" class="text-[13px] text-mute hover:text-ink">{t('common.viewAll')} ›</a>
			</div>
			{#if attention.length === 0}
				<Empty />
			{:else}
				<div class="table-wrap">
					<table class="table">
						<thead>
							<tr>
								<th>{t('comp.document')}</th>
								<th>{t('comp.owner')}</th>
								<th>{t('comp.expiry')}</th>
								<th>{t('common.status')}</th>
							</tr>
						</thead>
						<tbody>
							{#each attention as al, i (i)}
								<tr>
									<td>{al.document}</td>
									<td class="cell-trunc">
										{#if al.entity_type === 'vehicle'}
											<a class="link" href="#/vehicles/details?id={al.entity_id}">{al.label}</a>
										{:else}
											{al.label}
										{/if}
									</td>
									<td class="tabular-nums">{formatDate(al.expiry_date)}</td>
									<td><StatusBadge status={al.level} /></td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		</section>

		<section class="card min-w-0">
			<div class="card-head">
				<h3 class="label !text-ink">{t('overview.activeTrips')}</h3>
				<a href="#/trips" class="text-[13px] text-mute hover:text-ink">{t('common.viewAll')} ›</a>
			</div>
			{#if active.length === 0}
				<Empty />
			{:else}
				<div class="table-wrap">
					<table class="table">
						<thead>
							<tr>
								<th>{t('trips.route')}</th>
								<th>{t('trips.vehicle')}</th>
								<th>{t('trips.driver')}</th>
								<th>{t('trips.departure')}</th>
							</tr>
						</thead>
						<tbody>
							{#each active as tr (tr.id)}
								<tr>
									<td class="cell-trunc">{tr.origin} → {tr.destination}</td>
									<td><a class="link" href="#/vehicles/details?id={tr.vehicle_id}">{plateOf(tr.vehicle_id)}</a></td>
									<td class="cell-trunc">{driverOf(tr.driver_id)}</td>
									<td class="tabular-nums">{formatDateTime(tr.started_at)}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		</section>
	</div>
</div>
