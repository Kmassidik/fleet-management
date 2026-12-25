<script lang="ts">
	import Pager from '$lib/components/Pager.svelte';
	import Empty from '$lib/components/Empty.svelte';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import { fleet, refreshAll, userOf } from '$lib/stores/fleet.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { formatDateTime } from '$lib/format';

	const PAGE = 25;
	let page = $state(1);
	const paged = $derived(fleet.audits.slice((page - 1) * PAGE, page * PAGE));
	const payloadText = (p: unknown) => {
		try {
			return JSON.stringify(p);
		} catch {
			return '';
		}
	};
</script>

<PageHeader title={t('nav.audit')} crumbs={[{ label: t('nav.admin') }, { label: t('nav.audit') }]}>
	{#snippet actions()}
		<button type="button" class="btn" onclick={() => refreshAll()} disabled={fleet.loading}>{t('common.refresh')}</button>
	{/snippet}
</PageHeader>

<div class="page">
	<section class="card min-w-0">
		{#if paged.length === 0}
			<Empty />
		{:else}
			<div class="table-wrap scroll">
				<table class="table">
					<thead>
						<tr>
							<th>{t('audit.time')}</th>
							<th>{t('audit.action')}</th>
							<th>{t('audit.entity')}</th>
							<th>{t('audit.actor')}</th>
							<th>{t('audit.payload')}</th>
						</tr>
					</thead>
					<tbody>
						{#each paged as a (a.id)}
							<tr>
								<td class="tabular-nums">{formatDateTime(a.created_at)}</td>
								<td><span class="badge badge-mute normal-case tracking-normal">{a.action}</span></td>
								<td class="text-mute">{a.entity_type} · {String(a.entity_id).slice(0, 8)}</td>
								<td class="cell-trunc">{userOf(a.actor_user_id)}</td>
								<td class="cell-trunc max-w-[320px] text-xs text-mute" title={payloadText(a.payload)}>{payloadText(a.payload)}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Pager {page} pageSize={PAGE} total={fleet.audits.length} onchange={(p) => (page = p)} />
		{/if}
	</section>
</div>
