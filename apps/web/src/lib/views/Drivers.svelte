<script lang="ts">
	import Icon from '$lib/components/Icon.svelte';
	import Field from '$lib/components/Field.svelte';
	import Pager from '$lib/components/Pager.svelte';
	import Empty from '$lib/components/Empty.svelte';
	import Drawer from '$lib/components/Drawer.svelte';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import { fleet, refreshAll, plateOf } from '$lib/stores/fleet.svelte';
	import { notify } from '$lib/stores/toast.svelte';
	import { apiRequest } from '$lib/api/client';
	import { t } from '$lib/i18n/index.svelte';
	import { SIM_TYPES, simLabel, formatDate, daysUntil, levelOf } from '$lib/format';

	const PAGE = 20;
	const STATUSES = ['available', 'on_duty', 'off'];

	let q = $state('');
	let status = $state('');
	let page = $state(1);

	const rows = $derived(
		fleet.drivers.filter((d) => {
			const s = q.trim().toLowerCase();
			const hit = !s || [d.full_name, d.phone_wa].some((x) => String(x ?? '').toLowerCase().includes(s));
			return hit && (!status || d.status === status);
		})
	);
	const paged = $derived(rows.slice((page - 1) * PAGE, page * PAGE));
	$effect(() => {
		void [q, status];
		page = 1;
	});

	const waLink = (phone: string) => `https://wa.me/${String(phone).replace(/\D/g, '').replace(/^0/, '62')}`;

	const blank = () => ({
		user_id: '',
		full_name: '',
		phone_wa: '',
		sim_type: 'sim_b1',
		sim_expiry: '',
		assigned_vehicle_id: ''
	});
	const linked = $derived(new Set(fleet.drivers.map((d) => d.user_id).filter(Boolean)));
	const freeAccounts = $derived(fleet.users.filter((u) => u.role === 'driver' && !linked.has(u.id)));

	let form = $state(blank());
	let open = $state(false);
	let saving = $state(false);
	let formError = $state('');

	function close() {
		open = false;
		formError = '';
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		formError = '';
		try {
			await apiRequest('/api/drivers', {
				method: 'POST',
				body: JSON.stringify({
					...form,
					user_id: form.user_id || null,
					assigned_vehicle_id: form.assigned_vehicle_id || null
				})
			});
			notify(t('drivers.saved'));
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

<PageHeader title={t('nav.drivers')} crumbs={[{ label: t('nav.overview'), href: '#/overview' }, { label: t('nav.drivers') }]}>
	{#snippet actions()}
		<button type="button" class="btn btn-primary" onclick={() => (open = true)}>
			<Icon name="plus" size={16} />{t('drivers.add')}
		</button>
	{/snippet}
</PageHeader>

<div class="page">
	<section class="card min-w-0">
		<div class="toolbar">
			<label class="search">
				<Icon name="search" size={16} class="text-mute" />
				<input type="search" bind:value={q} placeholder={t('drivers.searchPh')} aria-label={t('common.search')} />
			</label>
			<select class="input w-full sm:w-48" bind:value={status} aria-label={t('common.status')}>
				<option value="">{t('common.allStatus')}</option>
				{#each STATUSES as s (s)}<option value={s}>{t(`st.${s}`)}</option>{/each}
			</select>
			<span class="text-[13px] text-mute tabular-nums sm:ml-auto">{rows.length} {t('overview.drivers')}</span>
		</div>

		{#if paged.length === 0}
			<Empty />
		{:else}
			<div class="table-wrap scroll">
				<table class="table">
					<thead>
						<tr>
							<th>{t('drivers.name')}</th>
							<th>{t('drivers.phone')}</th>
							<th>{t('drivers.sim')}</th>
							<th>{t('drivers.simExpiry')}</th>
							<th>{t('drivers.vehicle')}</th>
							<th>{t('common.status')}</th>
						</tr>
					</thead>
					<tbody>
						{#each paged as d (d.id)}
							{@const days = daysUntil(d.sim_expiry)}
							<tr>
								<td class="cell-trunc font-bold">{d.full_name}</td>
								<td>
									<a class="link font-normal" href={waLink(d.phone_wa)} target="_blank" rel="noopener noreferrer">{d.phone_wa}</a>
								</td>
								<td>{simLabel(d.sim_type)}</td>
								<td>
									<div class="flex items-center gap-2">
										<span class="tabular-nums">{formatDate(d.sim_expiry)}</span>
										{#if days !== null && levelOf(days) !== 'valid'}<StatusBadge status={levelOf(days)} />{/if}
									</div>
								</td>
								<td>
									{#if d.assigned_vehicle_id}
										<a class="link" href="#/vehicles/details?id={d.assigned_vehicle_id}">{plateOf(d.assigned_vehicle_id)}</a>
									{:else}
										<span class="text-mute">—</span>
									{/if}
								</td>
								<td><StatusBadge status={d.status} /></td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Pager {page} pageSize={PAGE} total={rows.length} onchange={(p) => (page = p)} />
		{/if}
	</section>
</div>

<Drawer {open} title={t('drivers.add')} onclose={close}>
	<form id="driver-form" class="flex flex-col gap-4" onsubmit={save}>
		{#if formError}<div class="alert-danger" role="alert">{formError}</div>{/if}
		<Field label={t('drivers.name')} id="d-name">
			<input id="d-name" class="input" required bind:value={form.full_name} autocomplete="off" />
		</Field>
		<Field label={t('drivers.phone')} id="d-phone">
			<input id="d-phone" class="input" type="tel" required bind:value={form.phone_wa} placeholder="0812…" />
		</Field>
		<div class="grid grid-cols-2 gap-4">
			<Field label={t('drivers.sim')} id="d-sim">
				<select id="d-sim" class="input" bind:value={form.sim_type}>
					{#each SIM_TYPES as [k, label] (k)}<option value={k}>{label}</option>{/each}
				</select>
			</Field>
			<Field label={t('drivers.simExpiry')} id="d-exp">
				<input id="d-exp" class="input" type="date" required bind:value={form.sim_expiry} />
			</Field>
		</div>
		<Field label="{t('drivers.vehicle')} ({t('common.optional')})" id="d-veh">
			<select id="d-veh" class="input" bind:value={form.assigned_vehicle_id}>
				<option value="">{t('drivers.none')}</option>
				{#each fleet.vehicles as v (v.id)}<option value={v.id}>{v.plate_number} · {v.brand} {v.model}</option>{/each}
			</select>
		</Field>
		<Field label="{t('drivers.account')} ({t('common.optional')})" id="d-acc">
			<select id="d-acc" class="input" bind:value={form.user_id}>
				<option value="">{t('drivers.noAccount')}</option>
				{#each freeAccounts as u (u.id)}<option value={u.id}>{u.full_name} · {u.email}</option>{/each}
			</select>
			<p class="mt-2 text-xs leading-5 text-mute">{t('drivers.accountHint')}</p>
		</Field>
	</form>
	{#snippet footer()}
		<button type="button" class="btn" onclick={close}>{t('common.cancel')}</button>
		<button type="submit" form="driver-form" class="btn btn-primary" disabled={saving}>
			{saving ? t('common.saving') : t('common.save')}
		</button>
	{/snippet}
</Drawer>
