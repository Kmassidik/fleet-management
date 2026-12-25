<script lang="ts">
	import { t } from '$lib/i18n/index.svelte';

	let { text }: { text?: string } = $props();
</script>

<p class="px-5 py-6 text-[13px] text-mute">{text ?? t('common.noData')}</p>
