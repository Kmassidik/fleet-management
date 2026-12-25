<script lang="ts">
	let {
		tabs,
		active,
		onchange
	}: { tabs: { id: string; label: string }[]; active: string; onchange: (id: string) => void } =
		$props();
</script>

<div class="overflow-x-auto border-b border-line">
	<div class="flex min-w-max gap-2 px-4 md:px-8" role="tablist">
		{#each tabs as tab (tab.id)}
			<button
				type="button"
				role="tab"
				aria-selected={tab.id === active}
				class="tab {tab.id === active ? 'tab-active' : ''}"
				onclick={() => onchange(tab.id)}
			>
				{tab.label}
			</button>
		{/each}
	</div>
</div>
