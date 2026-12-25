<script lang="ts">
	import type { Snippet } from 'svelte';

	let { title, children }: { title: string; children?: Snippet } = $props();
</script>

<div class="flex flex-wrap items-center justify-between gap-3">
	<h2 class="section-title">{title}</h2>
	{#if children}
		<div class="flex flex-wrap items-center gap-3 text-[13px] text-mute">{@render children()}</div>
	{/if}
</div>
