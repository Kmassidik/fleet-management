<script lang="ts">
	import Icon from '$lib/components/Icon.svelte';
	import Field from '$lib/components/Field.svelte';
	import Pager from '$lib/components/Pager.svelte';
	import Empty from '$lib/components/Empty.svelte';
	import Drawer from '$lib/components/Drawer.svelte';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import { fleet, refreshAll } from '$lib/stores/fleet.svelte';
	import { notify } from '$lib/stores/toast.svelte';
	import { apiRequest } from '$lib/api/client';
	import { param, navigate } from '$lib/router.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { VEHICLE_TYPES, typeLabel, formatNum, vehicleDocLevel } from '$lib/format';

	const PAGE = 20;
	const STATUSES = ['available', 'on_trip', 'maintenance', 'inactive'];

	let q = $state('');
	let status = $state('');
	let vtype = $state('');
	let page = $state(1);

	const rows = $derived(
		fleet.vehicles.filter((v) => {
			const s = q.trim().toLowerCase();
			const hit = !s || [v.plate_number, v.brand, v.model].some((x) => String(x ?? '').toLowerCase().includes(s));
			return hit && (!status || v.status === status) && (!vtype || v.vehicle_type === vtype);
		})
	);
	const paged = $derived(rows.slice((page - 1) * PAGE, page * PAGE));
	$effect(() => {
		void [q, status, vtype];
		page = 1;
	});

	// ── Add vehicle drawer ─────────────────────────────
	const blank = () => ({
		plate_number: '',
		brand: '',
		model: '',
		year: new Date().getFullYear(),
		vehicle_type: 'blind_van',
		odometer_km: 0,
		stnk_annual_expiry: '',
		stnk_5year_expiry: '',
		kir_expiry: '',
		insurance_expiry: ''
	});
	let form = $state(blank());
	let open = $state(false);
	let saving = $state(false);
	let formError = $state('');

	$effect(() => {
		if (param('new') === '1') open = true;
	});

	function close() {
		open = false;
		formError = '';
		if (param('new')) navigate('/vehicles');
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		formError = '';
		try {
			await apiRequest('/api/vehicles', {
				method: 'POST',
				body: JSON.stringify({
					...form,
					year: Number(form.year),
					odometer_km: Number(form.odometer_km),
					stnk_annual_expiry: form.stnk_annual_expiry || null,
					stnk_5year_expiry: form.stnk_5year_expiry || null,
					kir_expiry: form.kir_expiry || null,
					insurance_expiry: form.insurance_expiry || null
				})
			});
			notify(t('vehicles.saved'));
			form = blank();
			close();
			await refreshAll();
		} catch (err) {
			formError = (err as Error).message;
		} finally {
			saving = false;
		}
	}
</script>

<PageHeader
	title={t('nav.vehicles')}
	crumbs={[{ label: t('nav.overview'), href: '#/overview' }, { label: t('nav.vehicles') }]}
>
	{#snippet actions()}
		<button type="button" class="btn btn-primary" onclick={() => (open = true)}>
			<Icon name="plus" size={16} />{t('vehicles.add')}
		</button>
	{/snippet}
</PageHeader>

<div class="page">
	<section class="card min-w-0">
		<div class="toolbar">
			<label class="search">
				<Icon name="search" size={16} class="text-mute" />
				<input type="search" bind:value={q} placeholder={t('vehicles.searchPh')} aria-label={t('common.search')} />
			</label>
			<select class="input w-full sm:w-48" bind:value={status} aria-label={t('common.status')}>
				<option value="">{t('common.allStatus')}</option>
				{#each STATUSES as s (s)}<option value={s}>{t(`st.${s}`)}</option>{/each}
			</select>
			<select class="input w-full sm:w-48" bind:value={vtype} aria-label={t('vehicles.type')}>
				<option value="">{t('vehicles.allTypes')}</option>
				{#each VEHICLE_TYPES as [k, label] (k)}<option value={k}>{label}</option>{/each}
			</select>
			<span class="text-[13px] text-mute tabular-nums sm:ml-auto">{rows.length} {t('overview.vehicles')}</span>
		</div>

		{#if paged.length === 0}
			<Empty />
		{:else}
			<div class="table-wrap scroll">
				<table class="table">
					<thead>
						<tr>
							<th>{t('vehicles.plate')}</th>
							<th>{t('vehicles.unit')}</th>
							<th>{t('vehicles.type')}</th>
							<th>{t('vehicles.odometer')}</th>
							<th>{t('vehicles.docs')}</th>
							<th>{t('common.status')}</th>
						</tr>
					</thead>
					<tbody>
						{#each paged as v (v.id)}
							{@const lvl = vehicleDocLevel(v)}
							<tr>
								<td><a class="link" href="#/vehicles/details?id={v.id}">{v.plate_number}</a></td>
								<td class="cell-trunc">{v.brand} {v.model} · {v.year}</td>
								<td>{typeLabel(v.vehicle_type)}</td>
								<td class="tabular-nums">{formatNum(v.odometer_km)} km</td>
								<td>
									{#if lvl}<StatusBadge status={lvl} />{:else}<span class="text-mute">—</span>{/if}
								</td>
								<td><StatusBadge status={v.status} /></td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Pager {page} pageSize={PAGE} total={rows.length} onchange={(p) => (page = p)} />
		{/if}
	</section>
</div>

<Drawer {open} title={t('vehicles.add')} onclose={close}>
	<form id="vehicle-form" class="flex flex-col gap-4" onsubmit={save}>
		{#if formError}<div class="alert-danger" role="alert">{formError}</div>{/if}
		<Field label={t('vehicles.plate')} id="v-plate">
			<input id="v-plate" class="input uppercase" required bind:value={form.plate_number} placeholder="B 1234 XYZ" />
		</Field>
		<div class="grid grid-cols-2 gap-4">
			<Field label={t('vehicles.brand')} id="v-brand">
				<input id="v-brand" class="input" required bind:value={form.brand} placeholder="Toyota" />
			</Field>
			<Field label={t('vehicles.model')} id="v-model">
				<input id="v-model" class="input" required bind:value={form.model} placeholder="HiAce" />
			</Field>
		</div>
		<div class="grid grid-cols-2 gap-4">
			<Field label={t('vehicles.year')} id="v-year">
				<input id="v-year" class="input" type="number" min="1970" max="2100" required bind:value={form.year} />
			</Field>
			<Field label={t('vehicles.type')} id="v-type">
				<select id="v-type" class="input" bind:value={form.vehicle_type}>
					{#each VEHICLE_TYPES as [k, label] (k)}<option value={k}>{label}</option>{/each}
				</select>
			</Field>
		</div>
		<Field label="{t('vehicles.odometer')} (km)" id="v-odo">
			<input id="v-odo" class="input" type="number" min="0" required bind:value={form.odometer_km} />
		</Field>
		<div class="grid grid-cols-2 gap-4">
			<Field label={t('vehicles.stnkAnnual')} id="v-stnk1">
				<input id="v-stnk1" class="input" type="date" bind:value={form.stnk_annual_expiry} />
			</Field>
			<Field label={t('vehicles.stnk5')} id="v-stnk5">
				<input id="v-stnk5" class="input" type="date" bind:value={form.stnk_5year_expiry} />
			</Field>
			<Field label={t('vehicles.kir')} id="v-kir">
				<input id="v-kir" class="input" type="date" bind:value={form.kir_expiry} />
			</Field>
			<Field label={t('vehicles.insurance')} id="v-ins">
				<input id="v-ins" class="input" type="date" bind:value={form.insurance_expiry} />
			</Field>
		</div>
	</form>
	{#snippet footer()}
		<button type="button" class="btn" onclick={close}>{t('common.cancel')}</button>
		<button type="submit" form="vehicle-form" class="btn btn-primary" disabled={saving}>
			{saving ? t('common.saving') : t('common.save')}
		</button>
	{/snippet}
</Drawer>
