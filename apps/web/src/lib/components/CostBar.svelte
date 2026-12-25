<script lang="ts">
	import { formatRp } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';

	let { fuel = 0, service = 0, tax = 0 }: { fuel?: number; service?: number; tax?: number } = $props();

	const total = $derived(fuel + service + tax);
	const parts = $derived([
		{ key: 'costs.fuel', value: fuel, color: 'bg-brand-strong' },
		{ key: 'costs.maintenance', value: service, color: 'bg-brand' },
		{ key: 'costs.taxKir', value: tax, color: 'bg-warn' }
	]);
	const share = (v: number) => (total > 0 ? Math.round((v / total) * 100) : 0);
</script>

<div>
	<div class="flex h-3 w-full overflow-hidden bg-panel" role="img" aria-label={t('costs.split')}>
		{#if total > 0}
			{#each parts as p (p.key)}
				{#if p.value > 0}<div class={p.color} style="width: {(p.value / total) * 100}%"></div>{/if}
			{/each}
		{/if}
	</div>
	<dl class="mt-4 grid gap-4 sm:grid-cols-3">
		{#each parts as p (p.key)}
			<div class="flex min-w-0 items-start gap-2">
				<span class="mt-1 h-2 w-2 shrink-0 {p.color}"></span>
				<div class="min-w-0">
					<dt class="text-xs text-mute">{t(p.key)}</dt>
					<dd class="truncate text-sm font-bold tabular-nums">{formatRp(p.value)}</dd>
					<dd class="text-xs text-mute tabular-nums">{share(p.value)}%</dd>
				</div>
			</div>
		{/each}
	</dl>
</div>
