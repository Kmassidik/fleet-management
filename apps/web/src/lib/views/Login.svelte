<script lang="ts">
	import Icon from '$lib/components/Icon.svelte';
	import Field from '$lib/components/Field.svelte';
	import { apiRequest, setToken, type AuthUser } from '$lib/api/client';
	import { t, i18n, toggleLocale } from '$lib/i18n/index.svelte';

	let { onsuccess }: { onsuccess: (u: AuthUser) => void } = $props();

	let mode = $state<'login' | 'setup'>('login');
	let email = $state('');
	let password = $state('');
	let fullName = $state('');
	let token = $state('');
	let busy = $state(false);
	let error = $state('');

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			const res =
				mode === 'login'
					? await apiRequest<{ user: AuthUser; token: string }>('/api/auth/login', {
							method: 'POST',
							body: JSON.stringify({ email, password })
						})
					: await apiRequest<{ user: AuthUser; token: string }>('/api/auth/bootstrap', {
							method: 'POST',
							body: JSON.stringify({ bootstrap_token: token, email, full_name: fullName, password })
						});
			setToken(res.token);
			onsuccess(res.user);
		} catch (err) {
			error = (err as Error).message || t('login.failed');
		} finally {
			busy = false;
		}
	}
</script>

<div class="flex min-h-screen flex-col bg-panel">
	<div class="banner">FLEETOS · CONTROL PANEL</div>
	<div class="flex flex-1 items-center justify-center p-4">
		<div class="card w-full max-w-sm">
			<div class="flex min-h-[64px] items-center justify-between border-b border-line pr-4 pl-6">
				<div class="flex items-center gap-3">
					<span class="flex h-8 w-8 items-center justify-center border border-line bg-brand-soft text-brand-strong">
						<Icon name="truck" size={18} />
					</span>
					<span class="text-sm font-bold tracking-[0.2em]">FLEETOS</span>
				</div>
				<button type="button" class="btn btn-sm" onclick={toggleLocale} aria-label="Language">
					{i18n.locale === 'id' ? 'ID' : 'EN'}
				</button>
			</div>

			<form class="flex flex-col gap-4 px-6 py-6" onsubmit={submit}>
				<div>
					<h1 class="text-lg font-bold">{mode === 'login' ? t('login.title') : t('login.setupTitle')}</h1>
					<p class="mt-1 text-[13px] text-mute">{mode === 'login' ? t('login.sub') : t('login.setupSub')}</p>
				</div>

				{#if error}<div class="alert-danger" role="alert">{error}</div>{/if}

				{#if mode === 'setup'}
					<Field label={t('login.token')} id="l-token">
						<input id="l-token" class="input" type="password" required minlength="8" bind:value={token} />
					</Field>
					<Field label={t('login.name')} id="l-name">
						<input id="l-name" class="input" required bind:value={fullName} autocomplete="name" />
					</Field>
				{/if}
				<Field label={t('login.email')} id="l-email">
					<input id="l-email" class="input" type="email" required bind:value={email} autocomplete="email" />
				</Field>
				<Field label={t('login.password')} id="l-pass">
					<input
						id="l-pass"
						class="input"
						type="password"
						required
						minlength="8"
						bind:value={password}
						autocomplete={mode === 'login' ? 'current-password' : 'new-password'}
					/>
				</Field>

				<button type="submit" class="btn btn-primary w-full" disabled={busy}>
					{busy ? t('common.loading') : mode === 'login' ? t('login.signIn') : t('login.createAdmin')}
				</button>
				<button
					type="button"
					class="min-h-[44px] text-[13px] text-mute underline underline-offset-4 hover:text-ink"
					onclick={() => {
						mode = mode === 'login' ? 'setup' : 'login';
						error = '';
					}}
				>
					{mode === 'login' ? t('login.toSetup') : t('login.toLogin')}
				</button>
			</form>
		</div>
	</div>
</div>
