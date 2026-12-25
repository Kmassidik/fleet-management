<script lang="ts">
	import type { Snippet } from 'svelte';

	let { label, id, children }: { label: string; id: string; children: Snippet } = $props();
</script>

<div class="min-w-0">
	<label class="field-label" for={id}>{label}</label>
	{@render children()}
</div>
