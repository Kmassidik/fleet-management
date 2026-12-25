<script lang="ts">
	let {
		label,
		value,
		pct,
		sub,
		tone = 'ok'
	}: {
		label: string;
		value: string;
		pct: number;
		sub?: string;
		tone?: 'ok' | 'warn' | 'danger';
	} = $props();

	const p = $derived(Math.max(0, Math.min(100, Number(pct) || 0)));
	const color = $derived(
		tone === 'danger'
			? 'var(--color-danger)'
			: tone === 'warn'
				? 'var(--color-warn)'
				: 'var(--color-brand-strong)'
	);
</script>

<div class="card flex min-w-0 flex-col items-center px-4 pt-6 pb-5 text-center">
	<div class="label truncate">{label}</div>
	<svg viewBox="0 0 120 66" class="mt-4 w-full max-w-[180px]" role="img" aria-label="{label} {value}">
		<path d="M10 60 A50 50 0 0 1 110 60" fill="none" stroke="#e7e6e1" stroke-width="14" pathLength="100" />
		<path
			d="M10 60 A50 50 0 0 1 110 60"
			fill="none"
			stroke={color}
			stroke-width="14"
			pathLength="100"
			stroke-dasharray="{p} 100"
		/>
	</svg>
	<div class="-mt-6 text-xl font-bold tabular-nums text-ink">{value}</div>
	{#if sub}<div class="mt-2 truncate text-xs text-mute">{sub}</div>{/if}
</div>
