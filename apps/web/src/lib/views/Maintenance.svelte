<script lang="ts">
	import Icon from '$lib/components/Icon.svelte';
	import Field from '$lib/components/Field.svelte';
	import Pager from '$lib/components/Pager.svelte';
	import Empty from '$lib/components/Empty.svelte';
	import Drawer from '$lib/components/Drawer.svelte';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import { fleet, refreshAll, plateOf } from '$lib/stores/fleet.svelte';
	import { notify } from '$lib/stores/toast.svelte';
	import { apiRequest } from '$lib/api/client';
	import { param, navigate } from '$lib/router.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { SERVICE_TYPES, formatRp, formatNum, formatDate, todayISO } from '$lib/format';

	const PAGE = 20;
	let vehicle = $state('');
	let stype = $state('');
	let page = $state(1);

	const rows = $derived(
		fleet.maintenance.filter((m) => (!vehicle || m.vehicle_id === vehicle) && (!stype || m.service_type === stype))
	);
	const paged = $derived(rows.slice((page - 1) * PAGE, page * PAGE));
	const totalRp = $derived(rows.reduce((s, m) => s + (m.cost_rp ?? 0), 0));
	$effect(() => {
		void [vehicle, stype];
		page = 1;
	});

	const blank = () => ({
		vehicle_id: param('vehicle') ?? '',
		service_date: todayISO(),
		workshop_name: '',
		service_type: 'oil_change',
		odometer_km: 0,
		cost_rp: 0,
		next_service_km: '' as number | '',
		next_service_date: '',
		notes: ''
	});
	let form = $state(blank());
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
		if (param('new')) navigate('/maintenance');
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		formError = '';
		try {
			await apiRequest('/api/maintenance', {
				method: 'POST',
				body: JSON.stringify({
					vehicle_id: form.vehicle_id,
					service_date: form.service_date,
					workshop_name: form.workshop_name,
					service_type: form.service_type,
					odometer_km: Number(form.odometer_km),
					cost_rp: Number(form.cost_rp),
					next_service_km: form.next_service_km === '' ? null : Number(form.next_service_km),
					next_service_date: form.next_service_date || null,
					notes: form.notes
				})
			});
			notify(t('mnt.saved'));
			close();
			await refreshAll();
		} catch (err) {
			formError = (err as Error).message;
		} finally {
			saving = false;
		}
	}
</script>

<PageHeader title={t('nav.maintenance')} crumbs={[{ label: t('nav.overview'), href: '#/overview' }, { label: t('nav.maintenance') }]}>
	{#snippet actions()}
		<button type="button" class="btn btn-primary" onclick={openNew}><Icon name="plus" size={16} />{t('mnt.log')}</button>
	{/snippet}
</PageHeader>

<div class="page">
	<section class="card min-w-0">
		<div class="card-head">
			<h3 class="label !text-ink">{t('mnt.logs')}</h3>
			<span class="text-[13px] font-bold tabular-nums">{formatRp(totalRp)}</span>
		</div>
		<div class="toolbar">
			<select class="input w-full sm:w-64" bind:value={vehicle} aria-label={t('trips.vehicle')}>
				<option value="">{t('common.all')} — {t('nav.vehicles')}</option>
				{#each fleet.vehicles as v (v.id)}<option value={v.id}>{v.plate_number}</option>{/each}
			</select>
			<select class="input w-full sm:w-52" bind:value={stype} aria-label={t('mnt.type')}>
				<option value="">{t('common.all')} — {t('mnt.type')}</option>
				{#each SERVICE_TYPES as k (k)}<option value={k}>{t(`svc.${k}`)}</option>{/each}
			</select>
			<span class="text-[13px] text-mute tabular-nums sm:ml-auto">{rows.length}</span>
		</div>
		{#if paged.length === 0}
			<Empty />
		{:else}
			<div class="table-wrap scroll">
				<table class="table">
					<thead>
						<tr>
							<th>{t('mnt.date')}</th>
							<th>{t('trips.vehicle')}</th>
							<th>{t('mnt.workshop')}</th>
							<th>{t('mnt.type')}</th>
							<th>{t('vehicles.odometer')}</th>
							<th>{t('mnt.nextDate')}</th>
							<th class="text-right">{t('mnt.cost')}</th>
						</tr>
					</thead>
					<tbody>
						{#each paged as m (m.id)}
							<tr>
								<td class="tabular-nums">{formatDate(m.service_date)}</td>
								<td><a class="link" href="#/vehicles/details?id={m.vehicle_id}">{plateOf(m.vehicle_id)}</a></td>
								<td class="cell-trunc">{m.workshop_name}</td>
								<td>{t(`svc.${m.service_type}`)}</td>
								<td class="tabular-nums">{formatNum(m.odometer_km)} km</td>
								<td class="tabular-nums">
									{m.next_service_date ? formatDate(m.next_service_date) : m.next_service_km ? `${formatNum(m.next_service_km)} km` : '—'}
								</td>
								<td class="text-right font-bold tabular-nums">{formatRp(m.cost_rp)}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Pager {page} pageSize={PAGE} total={rows.length} onchange={(p) => (page = p)} />
		{/if}
	</section>
</div>

<Drawer {open} title={t('mnt.log')} onclose={close}>
	<form id="mnt-form" class="flex flex-col gap-4" onsubmit={save}>
		{#if formError}<div class="alert-danger" role="alert">{formError}</div>{/if}
		<Field label={t('trips.vehicle')} id="m-veh">
			<select id="m-veh" class="input" required bind:value={form.vehicle_id}>
				<option value="" disabled>{t('trips.pick')}</option>
				{#each fleet.vehicles as v (v.id)}<option value={v.id}>{v.plate_number} · {v.brand} {v.model}</option>{/each}
			</select>
		</Field>
		<div class="grid grid-cols-2 gap-4">
			<Field label={t('mnt.date')} id="m-date">
				<input id="m-date" class="input" type="date" required bind:value={form.service_date} />
			</Field>
			<Field label={t('mnt.type')} id="m-type">
				<select id="m-type" class="input" bind:value={form.service_type}>
					{#each SERVICE_TYPES as k (k)}<option value={k}>{t(`svc.${k}`)}</option>{/each}
				</select>
			</Field>
		</div>
		<Field label={t('mnt.workshop')} id="m-ws">
			<input id="m-ws" class="input" required bind:value={form.workshop_name} />
		</Field>
		<div class="grid grid-cols-2 gap-4">
			<Field label="{t('vehicles.odometer')} (km)" id="m-odo">
				<input id="m-odo" class="input" type="number" min="0" required bind:value={form.odometer_km} />
			</Field>
			<Field label={t('mnt.cost')} id="m-cost">
				<input id="m-cost" class="input" type="number" min="0" step="1000" required bind:value={form.cost_rp} />
			</Field>
			<Field label={t('mnt.nextKm')} id="m-nkm">
				<input id="m-nkm" class="input" type="number" min="0" bind:value={form.next_service_km} />
			</Field>
			<Field label={t('mnt.nextDate')} id="m-nd">
				<input id="m-nd" class="input" type="date" bind:value={form.next_service_date} />
			</Field>
		</div>
		<Field label="{t('mnt.notes')} ({t('common.optional')})" id="m-notes">
			<textarea id="m-notes" class="input" bind:value={form.notes}></textarea>
		</Field>
	</form>
	{#snippet footer()}
		<button type="button" class="btn" onclick={close}>{t('common.cancel')}</button>
		<button type="submit" form="mnt-form" class="btn btn-primary" disabled={saving}>
			{saving ? t('common.saving') : t('common.save')}
		</button>
	{/snippet}
</Drawer>
