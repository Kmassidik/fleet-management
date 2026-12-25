<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		title,
		crumbs = [],
		bordered = true,
		badge,
		actions
	}: {
		title: string;
		crumbs?: { label: string; href?: string }[];
		bordered?: boolean;
		badge?: Snippet;
		actions?: Snippet;
	} = $props();
</script>

<header
	class="flex flex-col gap-4 px-4 py-6 md:px-8 lg:flex-row lg:items-center lg:justify-between {bordered
		? 'border-b border-line'
		: ''}"
>
	<div class="min-w-0">
		<div class="flex flex-wrap items-center gap-3">
			<h1 class="truncate text-xl font-bold tracking-tight md:text-2xl">{title}</h1>
			{@render badge?.()}
		</div>
		{#if crumbs.length}
			<nav class="mt-2 flex flex-wrap items-center gap-2 text-[13px] text-mute" aria-label="Breadcrumb">
				{#each crumbs as c, i (i)}
					{#if i > 0}<span aria-hidden="true">›</span>{/if}
					{#if c.href}
						<a href={c.href} class="hover:text-ink">{c.label}</a>
					{:else}
						<span class="max-w-[240px] truncate" aria-current="page">{c.label}</span>
					{/if}
				{/each}
			</nav>
		{/if}
	</div>
	{#if actions}
		<div class="flex flex-wrap items-center gap-2 lg:gap-3">{@render actions()}</div>
	{/if}
</header>
