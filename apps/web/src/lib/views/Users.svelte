<script lang="ts">
	import Icon from '$lib/components/Icon.svelte';
	import Field from '$lib/components/Field.svelte';
	import Empty from '$lib/components/Empty.svelte';
	import Drawer from '$lib/components/Drawer.svelte';
	import PageHeader from '$lib/components/PageHeader.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import { fleet, refreshAll } from '$lib/stores/fleet.svelte';
	import { notify } from '$lib/stores/toast.svelte';
	import { apiRequest } from '$lib/api/client';
	import { t } from '$lib/i18n/index.svelte';
	import { formatDate } from '$lib/format';

	const ROLES = ['admin', 'dispatcher', 'driver'];
	const blank = () => ({ email: '', full_name: '', password: '', role: 'dispatcher' });
	let form = $state(blank());
	let open = $state(false);
	let saving = $state(false);
	let formError = $state('');

	function close() {
		open = false;
		formError = '';
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		formError = '';
		try {
			await apiRequest('/api/admin/users', { method: 'POST', body: JSON.stringify(form) });
			notify(t('users.saved'));
			form = blank();
			close();
			await refreshAll();
		} catch (err) {
			formError = (err as Error).message;
		} finally {
			saving = false;
		}
	}
</script>

<PageHeader title={t('nav.users')} crumbs={[{ label: t('nav.admin') }, { label: t('nav.users') }]}>
	{#snippet actions()}
		<button type="button" class="btn btn-primary" onclick={() => (open = true)}><Icon name="plus" size={16} />{t('users.add')}</button>
	{/snippet}
</PageHeader>

<div class="page">
	<section class="card min-w-0">
		{#if fleet.users.length === 0}
			<Empty />
		{:else}
			<div class="table-wrap scroll">
				<table class="table">
					<thead>
						<tr>
							<th>{t('users.name')}</th>
							<th>{t('users.email')}</th>
							<th>{t('users.role')}</th>
							<th>{t('users.active')}</th>
							<th>{t('users.created')}</th>
						</tr>
					</thead>
					<tbody>
						{#each fleet.users as u (u.id)}
							<tr>
								<td class="cell-trunc font-bold">{u.full_name}</td>
								<td class="cell-trunc">{u.email}</td>
								<td><StatusBadge status={u.role} /></td>
								<td>{#if u.is_active}<span class="text-brand-strong">●</span>{:else}<span class="text-mute">○</span>{/if}</td>
								<td class="tabular-nums">{formatDate(u.created_at)}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{/if}
	</section>
</div>

<Drawer {open} title={t('users.add')} onclose={close}>
	<form id="user-form" class="flex flex-col gap-4" onsubmit={save}>
		{#if formError}<div class="alert-danger" role="alert">{formError}</div>{/if}
		<Field label={t('users.name')} id="u-name">
			<input id="u-name" class="input" required bind:value={form.full_name} autocomplete="off" />
		</Field>
		<Field label={t('users.email')} id="u-email">
			<input id="u-email" class="input" type="email" required bind:value={form.email} autocomplete="off" />
		</Field>
		<Field label={t('users.password')} id="u-pass">
			<input id="u-pass" class="input" type="password" minlength="8" required bind:value={form.password} autocomplete="new-password" />
		</Field>
		<Field label={t('users.role')} id="u-role">
			<select id="u-role" class="input" bind:value={form.role}>
				{#each ROLES as r (r)}<option value={r}>{t(`st.${r}`)}</option>{/each}
			</select>
		</Field>
	</form>
	{#snippet footer()}
		<button type="button" class="btn" onclick={close}>{t('common.cancel')}</button>
		<button type="submit" form="user-form" class="btn btn-primary" disabled={saving}>
			{saving ? t('common.saving') : t('common.save')}
		</button>
	{/snippet}
</Drawer>
