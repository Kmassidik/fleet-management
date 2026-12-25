<script lang="ts">
	import Pager from '$lib/components/Pager.svelte';
	import Empty from '$lib/components/Empty.svelte';
	import StatCard from '$lib/components/StatCard.svelte';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import { fleet, refreshAll } from '$lib/stores/fleet.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { formatDate, formatNum } from '$lib/format';

	const PAGE = 20;
	const FILTERS = ['', 'expired', 'due_soon', 'valid'];

	let filter = $state('');
	let page = $state(1);

	const alerts = $derived<any[]>(fleet.compliance?.alerts ?? []);
	const s = $derived(fleet.compliance?.summary ?? { expired: 0, due_soon: 0, valid: 0 });
	const rows = $derived(alerts.filter((a) => !filter || a.level === filter));
	const paged = $derived(rows.slice((page - 1) * PAGE, page * PAGE));
	const countOf = (f: string) => (f ? alerts.filter((a) => a.level === f).length : alerts.length);
	$effect(() => {
		void filter;
		page = 1;
	});
</script>

<PageHeader title={t('comp.title')} crumbs={[{ label: t('nav.overview'), href: '#/overview' }, { label: t('comp.title') }]}>
	{#snippet actions()}
		<button type="button" class="btn" onclick={() => refreshAll()} disabled={fleet.loading}>{t('common.refresh')}</button>
	{/snippet}
</PageHeader>

<div class="page">
	<div class="grid gap-4 sm:grid-cols-3">
		<StatCard label={t('st.expired')} value={formatNum(s.expired)} sub={t('comp.expiredSub')} tone={s.expired ? 'danger' : undefined} />
		<StatCard label={t('st.due_soon')} value={formatNum(s.due_soon)} sub={t('comp.dueSub')} tone={s.due_soon ? 'warn' : undefined} />
		<StatCard label={t('st.valid')} value={formatNum(s.valid)} sub={t('comp.validSub')} tone="ok" />
	</div>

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
		{#if paged.length === 0}
			<Empty />
		{:else}
			<div class="table-wrap scroll">
				<table class="table">
					<thead>
						<tr>
							<th>{t('common.status')}</th>
							<th>{t('comp.document')}</th>
							<th>{t('comp.owner')}</th>
							<th>{t('comp.expiry')}</th>
							<th class="text-right">{t('comp.daysLeft')}</th>
						</tr>
					</thead>
					<tbody>
						{#each paged as a, i (`${a.entity_id}-${a.document}-${i}`)}
							<tr>
								<td><StatusBadge status={a.level} /></td>
								<td>{a.document}</td>
								<td class="cell-trunc">
									<span class="mr-2 text-xs text-mute uppercase">{t(a.entity_type === 'vehicle' ? 'comp.vehicle' : 'comp.driver')}</span>
									{#if a.entity_type === 'vehicle'}
										<a class="link" href="#/vehicles/details?id={a.entity_id}">{a.label}</a>
									{:else}
										<a class="link" href="#/drivers">{a.label}</a>
									{/if}
								</td>
								<td class="tabular-nums">{formatDate(a.expiry_date)}</td>
								<td
									class="text-right font-bold tabular-nums {a.level === 'expired'
										? 'text-danger'
										: a.level === 'due_soon'
											? 'text-warn'
											: ''}"
								>
									{a.days_remaining}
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
