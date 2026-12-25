<script lang="ts">
	import { toast } from '$lib/stores/toast.svelte';
</script>

{#if toast.msg}
	<div
		class="fixed bottom-4 left-1/2 z-[60] max-w-[calc(100vw-32px)] -translate-x-1/2 border px-4 py-3 text-[13px] font-semibold {toast.kind ===
		'err'
			? 'border-danger bg-[#fdeceb] text-danger'
			: 'border-brand-strong bg-brand-soft text-ink'}"
		role="status"
		aria-live="polite"
	>
		{toast.msg}
	</div>
{/if}
