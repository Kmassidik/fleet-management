<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		open,
		title,
		onclose,
		children
	}: { open: boolean; title: string; onclose: () => void; children: Snippet } = $props();
</script>

{#if open}
	<div class="fixed inset-0 z-50 flex flex-col justify-end">
		<button type="button" class="absolute inset-0 bg-ink/40" aria-label="Close" onclick={onclose}></button>
		<div
			class="relative max-h-[90vh] overflow-y-auto border-t border-line bg-white pb-[env(safe-area-inset-bottom)]"
			role="dialog"
			aria-modal="true"
			aria-label={title}
		>
			<div class="flex min-h-[56px] items-center justify-between border-b border-line pr-2 pl-4">
				<h2 class="section-title">{title}</h2>
				<button type="button" class="flex h-12 w-12 items-center justify-center text-xl" aria-label="Close" onclick={onclose}>×</button>
			</div>
			<div class="p-4">{@render children()}</div>
		</div>
	</div>
{/if}
