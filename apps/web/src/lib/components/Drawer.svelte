<script lang="ts">
	import type { Snippet } from 'svelte';
	import Icon from './Icon.svelte';
	import { t } from '$lib/i18n/index.svelte';

	let {
		open,
		title,
		onclose,
		children,
		footer
	}: {
		open: boolean;
		title: string;
		onclose: () => void;
		children: Snippet;
		footer?: Snippet;
	} = $props();

	function onkey(e: KeyboardEvent) {
		if (open && e.key === 'Escape') onclose();
	}
</script>

<svelte:window onkeydown={onkey} />

{#if open}
	<div class="fixed inset-0 z-50 flex justify-end">
		<button type="button" class="absolute inset-0 bg-ink/30" aria-label={t('common.close')} onclick={onclose}></button>
		<div
			class="relative flex h-full w-full max-w-md flex-col border-l border-line bg-white"
			role="dialog"
			aria-modal="true"
			aria-label={title}
		>
			<div class="flex min-h-[64px] items-center justify-between gap-4 border-b border-line pr-2 pl-6">
				<h2 class="section-title truncate">{title}</h2>
				<button type="button" class="icon-btn" aria-label={t('common.close')} onclick={onclose}>
					<Icon name="x" />
				</button>
			</div>
			<div class="flex-1 overflow-y-auto px-6 py-6">{@render children()}</div>
			{#if footer}
				<div class="flex justify-end gap-2 border-t border-line px-6 py-4">{@render footer()}</div>
			{/if}
		</div>
	</div>
{/if}
