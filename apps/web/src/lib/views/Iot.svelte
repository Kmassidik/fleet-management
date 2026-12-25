<script lang="ts">
	import Icon from '$lib/components/Icon.svelte';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import { fleet } from '$lib/stores/fleet.svelte';
	import { t } from '$lib/i18n/index.svelte';
</script>

<PageHeader title={t('iot.title')} crumbs={[{ label: t('nav.fleet') }, { label: t('iot.title') }]}>
	{#snippet badge()}<StatusBadge status="soon" />{/snippet}
</PageHeader>

<div class="page">
	<section class="card max-w-3xl">
		<div class="flex items-start gap-4 p-6">
			<span class="flex h-11 w-11 shrink-0 items-center justify-center border border-line bg-panel text-mute">
				<Icon name="radio" size={20} />
			</span>
			<p class="text-sm leading-6">{t('iot.desc')}</p>
		</div>
		<dl class="grid border-t border-line sm:grid-cols-2">
			<div class="border-b border-line px-6 py-4 sm:border-r sm:border-b-0">
				<dt class="label">{t('iot.hardware')}</dt>
				<dd class="mt-2 text-sm font-bold">{fleet.iot?.hardware ?? 'LilyGO TTGO T-A7670G R2'}</dd>
			</div>
			<div class="px-6 py-4">
				<dt class="label">{t('iot.subject')}</dt>
				<dd class="mt-2 text-sm font-bold">{fleet.iot?.subject_prefix ?? 'fleet.gps.<device_id>'}</dd>
			</div>
		</dl>
		<ol class="border-t border-line">
			{#each ['iot.roadmap1', 'iot.roadmap2', 'iot.roadmap3'] as k, i (k)}
				<li class="flex items-center gap-4 border-b border-line px-6 py-4 text-sm last:border-b-0">
					<span class="text-xs text-mute tabular-nums">0{i + 1}</span>
					<span class="flex-1">{t(k)}</span>
					<span class="badge badge-mute">{t('common.soon')}</span>
				</li>
			{/each}
		</ol>
	</section>
</div>
