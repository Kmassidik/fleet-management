<script lang="ts">
	import { statusTone } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';

	let { status, label }: { status: string; label?: string } = $props();
</script>

<span class="badge badge-{statusTone(status)}">{label ?? t(`st.${status}`)}</span>
