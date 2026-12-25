<script lang="ts">
	import { t } from '$lib/i18n/index.svelte';

	let {
		page,
		pageSize,
		total,
		onchange
	}: { page: number; pageSize: number; total: number; onchange: (p: number) => void } = $props();

	const pages = $derived(Math.max(1, Math.ceil(total / pageSize)));
	const from = $derived(total === 0 ? 0 : (page - 1) * pageSize + 1);
	const to = $derived(Math.min(page * pageSize, total));
</script>

{#if total > pageSize}
	<div class="flex items-center justify-between gap-4 border-t border-line px-5 py-3 text-[13px] text-mute">
		<span class="tabular-nums">{from}–{to} / {total}</span>
		<div class="flex gap-2">
			<button type="button" class="btn btn-sm" disabled={page <= 1} onclick={() => onchange(page - 1)}>
				‹ {t('common.prev')}
			</button>
			<button type="button" class="btn btn-sm" disabled={page >= pages} onclick={() => onchange(page + 1)}>
				{t('common.next')} ›
			</button>
		</div>
	</div>
{/if}
