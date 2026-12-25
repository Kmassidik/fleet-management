<script lang="ts">
	import Icon from '$lib/components/Icon.svelte';
	import Field from '$lib/components/Field.svelte';
	import Pager from '$lib/components/Pager.svelte';
	import Empty from '$lib/components/Empty.svelte';
	import Drawer from '$lib/components/Drawer.svelte';
	import CostBar from '$lib/components/CostBar.svelte';
	import StatCard from '$lib/components/StatCard.svelte';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import SectionHead from '$lib/components/SectionHead.svelte';
	import { fleet, refreshAll, plateOf } from '$lib/stores/fleet.svelte';
	import { notify } from '$lib/stores/toast.svelte';
	import { apiRequest, downloadCsv, getApiBase, uploadReceipt } from '$lib/api/client';
	import { param, navigate } from '$lib/router.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { FUEL_TYPES, fuelLabel, formatRp, formatNum, formatDateTime } from '$lib/format';

	const PAGE = 20;
	const a = $derived(fleet.analytics);

	let q = $state('');
	let ftype = $state('');
	let page = $state(1);
	const rows = $derived(
		fleet.fuel.filter((f) => {
			const s = q.trim().toLowerCase();
			return (!s || plateOf(f.vehicle_id).toLowerCase().includes(s)) && (!ftype || f.fuel_type === ftype);
		})
	);
	const paged = $derived(rows.slice((page - 1) * PAGE, page * PAGE));
	$effect(() => {
		void [q, ftype];
		page = 1;
	});

	const blank = () => ({
		vehicle_id: param('vehicle') ?? '',
		fuel_type: 'solar_biosolar',
		liters: 0,
		total_cost_rp: 0,
		odometer_km: 0
	});
	let form = $state(blank());
	let receiptFile = $state<File | null>(null);
	let open = $state(false);
	let saving = $state(false);
	let formError = $state('');

	$effect(() => {
		if (param('new') === '1') {
			form = blank();
			const v = fleet.vehicles.find((x) => x.id === form.vehicle_id);
			if (v) form.odometer_km = v.odometer_km;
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
		if (param('new')) navigate('/costs');
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		formError = '';
		try {
			const receipt_url = receiptFile ? await uploadReceipt(receiptFile) : null;
			await apiRequest('/api/fuel', {
				method: 'POST',
				body: JSON.stringify({
					vehicle_id: form.vehicle_id,
					fuel_type: form.fuel_type,
					liters: Number(form.liters),
					total_cost_rp: Number(form.total_cost_rp),
					odometer_km: Number(form.odometer_km),
					receipt_url
				})
			});
			receiptFile = null;
			notify(t('costs.saved'));
			close();
			await refreshAll();
		} catch (err) {
			formError = (err as Error).message;
		} finally {
			saving = false;
		}
	}
</script>

<PageHeader title={t('nav.fuelCosts')} crumbs={[{ label: t('nav.overview'), href: '#/overview' }, { label: t('nav.fuelCosts') }]}>
	{#snippet actions()}
		<button type="button" class="btn" onclick={() => downloadCsv('fuel')}>CSV BBM</button>
		<button type="button" class="btn" onclick={() => downloadCsv('trips')}>CSV Trip</button>
		<button type="button" class="btn btn-primary" onclick={openNew}><Icon name="plus" size={16} />{t('costs.logFuel')}</button>
	{/snippet}
</PageHeader>

<div class="page">
	<SectionHead title={t('costs.total')} />
	{#if a}
		<div class="grid grid-cols-2 gap-4 md:grid-cols-3 xl:grid-cols-6">
			<StatCard label={t('costs.total')} value={formatRp(a.total_cost_rp)} />
			<StatCard label={t('costs.fuel')} value={formatRp(a.fuel_cost_rp)} sub="{formatNum(a.total_liters, 1)} L" />
			<StatCard label={t('costs.maintenance')} value={formatRp(a.maintenance_cost_rp)} />
			<StatCard label={t('costs.taxKir')} value={formatRp(a.tax_kir_cost_rp)} />
			<StatCard label={t('detail.kmpl')} value={formatNum(a.efficiency?.km_per_liter, 1)} sub={t('costs.efficiencySub')} />
			<StatCard label={t('detail.rpkm')} value={formatRp(a.efficiency?.rp_per_km)} sub="{formatNum(a.total_distance_km)} km" />
		</div>
		<div class="card p-5">
			<div class="label mb-4">{t('costs.split')}</div>
			<CostBar fuel={a.fuel_cost_rp} service={a.maintenance_cost_rp} tax={a.tax_kir_cost_rp} />
		</div>
	{:else}
		<div class="card"><Empty /></div>
	{/if}

	<section class="card min-w-0">
		<div class="card-head">
			<h3 class="label !text-ink">{t('costs.fuelLogs')}</h3>
			<span class="text-[13px] text-mute tabular-nums">{rows.length}</span>
		</div>
		<div class="toolbar">
			<label class="search">
				<Icon name="search" size={16} class="text-mute" />
				<input type="search" bind:value={q} placeholder={t('vehicles.plate')} aria-label={t('common.search')} />
			</label>
			<select class="input w-full sm:w-52" bind:value={ftype} aria-label={t('costs.fuelType')}>
				<option value="">{t('common.all')}</option>
				{#each FUEL_TYPES as [k, label] (k)}<option value={k}>{label}</option>{/each}
			</select>
		</div>
		{#if paged.length === 0}
			<Empty />
		{:else}
			<div class="table-wrap scroll">
				<table class="table">
					<thead>
						<tr>
							<th>{t('costs.date')}</th>
							<th>{t('trips.vehicle')}</th>
							<th>{t('costs.fuelType')}</th>
							<th>{t('costs.liters')}</th>
							<th>{t('vehicles.odometer')}</th>
							<th>Struk</th>
							<th class="text-right">{t('costs.totalCost')}</th>
						</tr>
					</thead>
					<tbody>
						{#each paged as f (f.id)}
							<tr>
								<td class="tabular-nums">{formatDateTime(f.logged_at)}</td>
								<td><a class="link" href="#/vehicles/details?id={f.vehicle_id}">{plateOf(f.vehicle_id)}</a></td>
								<td>{fuelLabel(f.fuel_type)}</td>
								<td class="tabular-nums">{formatNum(f.liters, 2)} L</td>
								<td class="tabular-nums">{formatNum(f.odometer_km)} km</td>
								<td>
									{#if f.receipt_url}
										<a class="link" href="{getApiBase()}{f.receipt_url}" target="_blank" rel="noopener noreferrer">Lihat</a>
									{:else}
										<span class="text-mute">—</span>
									{/if}
								</td>
								<td class="text-right font-bold tabular-nums">{formatRp(f.total_cost_rp)}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Pager {page} pageSize={PAGE} total={rows.length} onchange={(p) => (page = p)} />
		{/if}
	</section>
</div>

<Drawer {open} title={t('costs.logFuel')} onclose={close}>
	<form id="fuel-form" class="flex flex-col gap-4" onsubmit={save}>
		{#if formError}<div class="alert-danger" role="alert">{formError}</div>{/if}
		<Field label={t('trips.vehicle')} id="f-veh">
			<select id="f-veh" class="input" required bind:value={form.vehicle_id}>
				<option value="" disabled>{t('trips.pick')}</option>
				{#each fleet.vehicles as v (v.id)}<option value={v.id}>{v.plate_number} · {v.brand} {v.model}</option>{/each}
			</select>
		</Field>
		<Field label={t('costs.fuelType')} id="f-type">
			<select id="f-type" class="input" bind:value={form.fuel_type}>
				{#each FUEL_TYPES as [k, label] (k)}<option value={k}>{label}</option>{/each}
			</select>
		</Field>
		<div class="grid grid-cols-2 gap-4">
			<Field label={t('costs.liters')} id="f-l">
				<input id="f-l" class="input" type="number" min="0.01" step="0.01" required bind:value={form.liters} />
			</Field>
			<Field label={t('costs.totalCost')} id="f-rp">
				<input id="f-rp" class="input" type="number" min="0" step="100" required bind:value={form.total_cost_rp} />
			</Field>
		</div>
		<Field label="{t('vehicles.odometer')} (km)" id="f-odo">
			<input id="f-odo" class="input" type="number" min="0" required bind:value={form.odometer_km} />
		</Field>
		<Field label="Foto struk ({t('common.optional')})" id="f-rcpt">
			<input
				id="f-rcpt"
				class="input py-2"
				type="file"
				accept="image/*,application/pdf"
				onchange={(e) => (receiptFile = (e.currentTarget.files?.[0] ?? null))}
			/>
		</Field>
	</form>
	{#snippet footer()}
		<button type="button" class="btn" onclick={close}>{t('common.cancel')}</button>
		<button type="submit" form="fuel-form" class="btn btn-primary" disabled={saving}>
			{saving ? t('common.saving') : t('common.save')}
		</button>
	{/snippet}
</Drawer>
