<script lang="ts">
	let {
		label,
		value,
		sub,
		tone,
		size = 'md'
	}: {
		label: string;
		value: string | number;
		sub?: string;
		tone?: 'ok' | 'warn' | 'danger';
		size?: 'md' | 'lg';
	} = $props();

	const color = $derived(
		tone === 'danger'
			? 'text-danger'
			: tone === 'warn'
				? 'text-warn'
				: tone === 'ok'
					? 'text-brand-strong'
					: 'text-ink'
	);
</script>

<div class="card flex min-w-0 flex-col p-5">
	<div class="label truncate">{label}</div>
	<div
		class="mt-3 truncate font-bold tabular-nums {color} {size === 'lg'
			? 'text-4xl md:text-5xl'
			: 'text-2xl'}"
	>
		{value}
	</div>
	{#if sub}<div class="mt-2 text-xs leading-5 text-mute">{sub}</div>{/if}
</div>
