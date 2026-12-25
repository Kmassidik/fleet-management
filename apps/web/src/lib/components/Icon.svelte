<script lang="ts">
	import { icons, type IconName } from './icons';

	let {
		name,
		size = 18,
		class: cls = ''
	}: { name: IconName; size?: number; class?: string } = $props();
</script>

<svg
	width={size}
	height={size}
	viewBox="0 0 24 24"
	fill="none"
	stroke="currentColor"
	stroke-width="1.6"
	stroke-linecap="round"
	stroke-linejoin="round"
	class="shrink-0 {cls}"
	aria-hidden="true">{@html icons[name]}</svg
>
