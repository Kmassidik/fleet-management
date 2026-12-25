<script lang="ts">
	import { onMount } from 'svelte';
	import Sheet from './lib/Sheet.svelte';
	import { api, ApiError, NetworkError, getBase, setBase, getToken, setToken, uploadReceipt, type AuthUser } from './lib/api';
	import { queue, send, flush } from './lib/queue.svelte';
	import { i18n, setLocale, t } from './lib/i18n.svelte';
	import {
		FUEL_TYPES,
		daysUntil,
		formatDate,
		formatDateTime,
		formatNum,
		formatRp,
		fuelLabel,
		simLabel,
		statusTone
	} from './lib/format';

	const APP_VERSION = '0.1.0';
	const CACHE_KEY = 'driver_cache';

	type Tab = 'trips' | 'fuel' | 'history' | 'profile';

	// ── Session & data ─────────────────────────────────
	let ready = $state(false);
	let user = $state<AuthUser | null>(null);
	let driver = $state<any>(null);
	let vehicle = $state<any>(null);
	let trips = $state<any[]>([]);
	let vehicles = $state<any[]>([]);
	let fuelLogs = $state<any[]>([]);
	let offline = $state(false);
	let loading = $state(false);
	let fatal = $state('');
	let updatedAt = $state<Date | null>(null);
	let tab = $state<Tab>('trips');

	let toastMsg = $state('');
	let toastTimer: ReturnType<typeof setTimeout> | undefined;
	function toast(msg: string) {
		toastMsg = msg;
		clearTimeout(toastTimer);
		toastTimer = setTimeout(() => (toastMsg = ''), 3200);
	}

	const plateOf = (id: string) => vehicles.find((v) => v.id === id)?.plate_number ?? '—';
	const active = $derived(trips.find((tr) => tr.status === 'in_progress'));
	const upcoming = $derived(
		trips
			.filter((tr) => tr.status === 'scheduled')
			.sort((a, b) => a.scheduled_departure.localeCompare(b.scheduled_departure))
	);
	const history = $derived(trips.filter((tr) => tr.status === 'completed' || tr.status === 'cancelled'));
	const totalKm = $derived(history.reduce((s, tr) => s + (tr.distance_km ?? 0), 0));
	const simDays = $derived(driver ? daysUntil(driver.sim_expiry) : null);

	function saveCache() {
		localStorage.setItem(
			CACHE_KEY,
			JSON.stringify({ user, driver, vehicle, trips, vehicles, fuelLogs, at: Date.now() })
		);
	}

	function loadCache() {
		try {
			const c = JSON.parse(localStorage.getItem(CACHE_KEY) || 'null');
			if (!c) return;
			user = c.user;
			driver = c.driver;
			vehicle = c.vehicle;
			trips = c.trips ?? [];
			vehicles = c.vehicles ?? [];
			fuelLogs = c.fuelLogs ?? [];
			updatedAt = c.at ? new Date(c.at) : null;
		} catch {
			/* ignore */
		}
	}

	async function load() {
		if (loading) return;
		loading = true;
		try {
			await flush();
			const [me, tr, fu] = await Promise.all([
				api<{ driver: any; vehicle: any }>('/api/me/driver'),
				api<{ trips: any[]; vehicles: any[] }>('/api/me/trips?limit=50'),
				api<{ fuel_logs: any[] }>('/api/me/fuel?limit=30')
			]);
			driver = me.driver;
			vehicle = me.vehicle;
			trips = tr.trips ?? [];
			vehicles = tr.vehicles ?? [];
			fuelLogs = fu.fuel_logs ?? [];
			offline = false;
			fatal = '';
			updatedAt = new Date();
			saveCache();
		} catch (e) {
			if (e instanceof NetworkError) {
				offline = true;
			} else if (e instanceof ApiError && e.status === 401) {
				logout();
			} else if (e instanceof ApiError && e.status === 404) {
				fatal = t('err.noDriver');
			} else {
				fatal = (e as Error).message;
			}
		} finally {
			loading = false;
		}
	}

	// ── Login ──────────────────────────────────────────
	let server = $state(getBase());
	let email = $state('');
	let password = $state('');
	let loginBusy = $state(false);
	let loginError = $state('');

	async function login(e: SubmitEvent) {
		e.preventDefault();
		loginBusy = true;
		loginError = '';
		try {
			setBase(server);
			const res = await api<{ user: AuthUser; token: string }>('/api/auth/login', {
				method: 'POST',
				body: JSON.stringify({ email, password })
			});
			if (res.user.role !== 'driver') {
				loginError = t('login.notDriver');
				return;
			}
			setToken(res.token);
			user = res.user;
			password = '';
			await load();
		} catch (err) {
			loginError = err instanceof ApiError ? err.message : t('login.failed');
		} finally {
			loginBusy = false;
		}
	}

	function logout() {
		setToken(null);
		localStorage.removeItem(CACHE_KEY);
		user = null;
		driver = null;
		vehicle = null;
		trips = [];
		fuelLogs = [];
		fatal = '';
		tab = 'trips';
	}

	// ── Trip start / finish sheet ──────────────────────
	let sheet = $state<{ trip: any; mode: 'start' | 'complete' } | null>(null);
	let odo = $state<number | ''>('');
	let sheetBusy = $state(false);
	let sheetError = $state('');

	function openSheet(trip: any, mode: 'start' | 'complete') {
		if (mode === 'start' && active) {
			toast(t('trips.onlyOne'));
			return;
		}
		sheetError = '';
		const v = vehicles.find((x) => x.id === trip.vehicle_id);
		odo = mode === 'start' ? (v?.odometer_km ?? '') : (trip.start_odometer_km ?? '');
		sheet = { trip, mode };
	}

	async function submitSheet(e: SubmitEvent) {
		e.preventDefault();
		if (!sheet || odo === '') return;
		sheetBusy = true;
		sheetError = '';
		const { trip, mode } = sheet;
		const km = Number(odo);
		try {
			const result = await send(
				`/api/trips/${trip.id}/${mode}`,
				{ odometer_km: km },
				`${mode === 'start' ? t('trips.start') : t('trips.finish')} · ${trip.origin} → ${trip.destination}`
			);
			// Optimistic local update so the driver sees progress even offline.
			trips = trips.map((x) =>
				x.id !== trip.id
					? x
					: mode === 'start'
						? { ...x, status: 'in_progress', start_odometer_km: km, started_at: new Date().toISOString() }
						: {
								...x,
								status: 'completed',
								end_odometer_km: km,
								distance_km: Math.max(0, km - (x.start_odometer_km ?? 0)),
								completed_at: new Date().toISOString()
							}
			);
			saveCache();
			sheet = null;
			toast(result === 'queued' ? t('queue.queued') : t(mode === 'start' ? 'trips.started' : 'trips.completed'));
			if (result === 'sent') load();
		} catch (err) {
			sheetError = (err as Error).message;
		} finally {
			sheetBusy = false;
		}
	}

	// ── Fuel log ───────────────────────────────────────
	const fuelVehicleId = $derived(active?.vehicle_id ?? vehicle?.id ?? '');
	let fuelType = $state('solar_biosolar');
	let liters = $state<number | ''>('');
	let totalRp = $state<number | ''>('');
	let fuelOdo = $state<number | ''>('');
	let receiptFile = $state<File | null>(null);
	let fuelBusy = $state(false);
	let fuelError = $state('');
	const perLiter = $derived(liters && totalRp ? Number(totalRp) / Number(liters) : 0);

	async function saveFuel(e: SubmitEvent) {
		e.preventDefault();
		if (!fuelVehicleId) return;
		fuelBusy = true;
		fuelError = '';
		try {
			let receipt_url: string | null = null;
			if (receiptFile) {
				try {
					receipt_url = await uploadReceipt(receiptFile);
				} catch (ue) {
					if (!(ue instanceof NetworkError)) throw ue;
				}
			}
			const body = {
				vehicle_id: fuelVehicleId,
				driver_id: driver?.id ?? null,
				trip_id: active?.id ?? null,
				fuel_type: fuelType,
				liters: Number(liters),
				total_cost_rp: Number(totalRp),
				odometer_km: Number(fuelOdo),
				receipt_url
			};
			const result = await send('/api/fuel', body, `${t('fuel.title')} · ${formatRp(body.total_cost_rp)}`);
			toast(result === 'queued' ? t('queue.queued') : t('fuel.saved'));
			liters = '';
			totalRp = '';
			fuelOdo = '';
			receiptFile = null;
			if (result === 'sent') load();
		} catch (err) {
			fuelError = (err as Error).message;
		} finally {
			fuelBusy = false;
		}
	}

	// ── Settings ───────────────────────────────────────
	let settingsServer = $state(getBase());
	function saveSettings(e: SubmitEvent) {
		e.preventDefault();
		setBase(settingsServer);
		toast(t('profile.saved'));
		load();
	}

	async function retryQueue() {
		const n = await flush();
		if (n > 0) load();
	}

	onMount(() => {
		if (getToken()) {
			loadCache();
			if (!user) user = { id: '', email: '', full_name: '', role: 'driver' };
			load();
		}
		ready = true;

		const onOnline = () => {
			offline = false;
			retryQueue().then(load);
		};
		const onVisible = () => {
			if (document.visibilityState === 'visible' && getToken()) load();
		};
		window.addEventListener('online', onOnline);
		document.addEventListener('visibilitychange', onVisible);
		const timer = setInterval(() => {
			if (getToken() && queue.jobs.length) retryQueue();
		}, 20_000);
		return () => {
			window.removeEventListener('online', onOnline);
			document.removeEventListener('visibilitychange', onVisible);
			clearInterval(timer);
		};
	});
</script>

{#snippet tripCard(tr: any, primary: boolean)}
	<article class="card">
		<div class="flex items-start justify-between gap-3 border-b border-line px-4 py-3">
			<div class="min-w-0">
				<div class="text-base leading-6 font-bold break-words">{tr.origin} → {tr.destination}</div>
				<div class="mt-1 text-[13px] text-mute">{plateOf(tr.vehicle_id)}</div>
			</div>
			<span class="badge badge-{statusTone(tr.status)} shrink-0">{t(`st.${tr.status}`)}</span>
		</div>
		<dl class="grid grid-cols-2 gap-4 px-4 py-3 text-[13px]">
			<div>
				<dt class="label">{tr.status === 'in_progress' ? t('trips.startedAt') : t('trips.departure')}</dt>
				<dd class="mt-1">{formatDateTime(tr.status === 'in_progress' ? tr.started_at : tr.scheduled_departure)}</dd>
			</div>
			{#if tr.status === 'in_progress'}
				<div>
					<dt class="label">{t('trips.odoNow')}</dt>
					<dd class="mt-1 tabular-nums">{formatNum(tr.start_odometer_km)} km</dd>
				</div>
			{/if}
			{#if tr.cargo_notes}
				<div class="col-span-2">
					<dt class="label">{t('trips.cargo')}</dt>
					<dd class="mt-1 break-words">{tr.cargo_notes}</dd>
				</div>
			{/if}
		</dl>
		{#if primary}
			<div class="px-4 pb-4">
				{#if tr.status === 'in_progress'}
					<button type="button" class="btn btn-primary btn-lg w-full" onclick={() => openSheet(tr, 'complete')}>
						{t('trips.finish')}
					</button>
				{:else}
					<button type="button" class="btn btn-lg w-full" onclick={() => openSheet(tr, 'start')}>
						{t('trips.start')}
					</button>
				{/if}
			</div>
		{/if}
	</article>
{/snippet}

{#if !ready}
	<div class="flex min-h-screen items-center justify-center text-[13px] text-mute">{t('common.loading')}</div>
{:else if !user}
	<!-- ── Login ── -->
	<div class="flex min-h-screen flex-col">
		<div class="banner">{t('app.title')}</div>
		<form class="mx-auto flex w-full max-w-md flex-1 flex-col gap-4 p-4 pt-8" onsubmit={login}>
			<div>
				<h1 class="text-xl font-bold">{t('login.title')}</h1>
				<p class="mt-1 text-[13px] text-mute">{t('login.sub')}</p>
			</div>
			{#if loginError}<div class="notice notice-danger" role="alert">{loginError}</div>{/if}
			<div>
				<label class="field-label" for="l-email">{t('login.email')}</label>
				<input id="l-email" class="input" type="email" inputmode="email" autocomplete="email" required bind:value={email} />
			</div>
			<div>
				<label class="field-label" for="l-pass">{t('login.password')}</label>
				<input id="l-pass" class="input" type="password" autocomplete="current-password" required bind:value={password} />
			</div>
			<div>
				<label class="field-label" for="l-server">{t('login.server')}</label>
				<input id="l-server" class="input" type="url" inputmode="url" required bind:value={server} />
			</div>
			<button type="submit" class="btn btn-primary btn-lg mt-2 w-full" disabled={loginBusy}>
				{loginBusy ? t('common.loading') : t('login.signIn')}
			</button>
			<div class="mt-auto flex justify-center gap-2 pb-[env(safe-area-inset-bottom)]">
				<button type="button" class="btn {i18n.locale === 'id' ? 'btn-primary' : ''}" onclick={() => setLocale('id')}>ID</button>
				<button type="button" class="btn {i18n.locale === 'en' ? 'btn-primary' : ''}" onclick={() => setLocale('en')}>EN</button>
			</div>
		</form>
	</div>
{:else}
	<!-- ── App shell ── -->
	<div class="flex min-h-screen flex-col">
		<header class="banner sticky top-0 z-30">{t('app.title')}</header>

		<main class="mx-auto flex w-full max-w-xl flex-1 flex-col gap-4 p-4 pb-[calc(88px+env(safe-area-inset-bottom))]">
			{#if offline}<div class="notice notice-mute">{t('common.offline')}</div>{/if}
			{#if queue.jobs.length}
				<div class="notice notice-warn flex items-center justify-between gap-3">
					<span>{t('queue.pending', { n: queue.jobs.length })}</span>
					<button type="button" class="btn shrink-0" onclick={retryQueue} disabled={queue.syncing}>{t('queue.retry')}</button>
				</div>
			{/if}
			{#if queue.lastError}
				<button type="button" class="notice notice-danger text-left" onclick={() => (queue.lastError = '')}>
					{t('queue.rejected')}: {queue.lastError}
				</button>
			{/if}
			{#if fatal}<div class="notice notice-danger">{fatal}</div>{/if}

			{#if tab === 'trips'}
				{#if simDays !== null && simDays < 0}
					<div class="notice notice-danger">{t('sim.expired')}</div>
				{:else if simDays !== null && simDays <= 30}
					<div class="notice notice-warn">{t('sim.due', { d: simDays })}</div>
				{/if}

				<div class="flex items-center justify-between">
					<h2 class="section-title">{active ? t('trips.active') : t('trips.next')}</h2>
					<button type="button" class="btn" onclick={load} disabled={loading}>
						{loading ? t('common.loading') : t('common.refresh')}
					</button>
				</div>

				{#if active}
					{@render tripCard(active, true)}
					{#if upcoming.length}<h2 class="section-title mt-2">{t('trips.next')}</h2>{/if}
				{/if}

				{#if !active && upcoming.length === 0}
					<p class="card p-4 text-[13px] text-mute">{t('trips.none')}</p>
				{/if}
				{#each upcoming as tr, i (tr.id)}
					{@render tripCard(tr, !active && i === 0)}
				{/each}

				{#if updatedAt}
					<p class="text-center text-xs text-mute">
						{t('common.updated')} {updatedAt.toLocaleTimeString('id-ID', { hour: '2-digit', minute: '2-digit' })}
					</p>
				{/if}
			{:else if tab === 'fuel'}
				<h2 class="section-title">{t('fuel.title')}</h2>
				{#if !fuelVehicleId}
					<p class="card p-4 text-[13px] text-mute">{t('fuel.noVehicle')}</p>
				{:else}
					<form class="card flex flex-col gap-4 p-4" onsubmit={saveFuel}>
						{#if fuelError}<div class="notice notice-danger" role="alert">{fuelError}</div>{/if}
						<div>
							<span class="field-label">{t('fuel.vehicle')}</span>
							<div class="text-base font-bold">{plateOf(fuelVehicleId) !== '—' ? plateOf(fuelVehicleId) : vehicle?.plate_number}</div>
						</div>
						<div>
							<span class="field-label">{t('fuel.type')}</span>
							<div class="seg" role="radiogroup" aria-label={t('fuel.type')}>
								{#each FUEL_TYPES as [k, label] (k)}
									<button
										type="button"
										role="radio"
										aria-checked={fuelType === k}
										class="seg-btn {fuelType === k ? 'seg-btn-active' : ''}"
										onclick={() => (fuelType = k)}>{label}</button
									>
								{/each}
							</div>
						</div>
						<div class="grid grid-cols-2 gap-4">
							<div>
								<label class="field-label" for="f-l">{t('fuel.liters')}</label>
								<input id="f-l" class="input" type="number" inputmode="decimal" min="0.01" step="0.01" required bind:value={liters} />
							</div>
							<div>
								<label class="field-label" for="f-rp">{t('fuel.total')}</label>
								<input id="f-rp" class="input" type="number" inputmode="numeric" min="0" step="100" required bind:value={totalRp} />
							</div>
						</div>
						{#if perLiter > 0}<p class="-mt-2 text-xs text-mute">{t('fuel.perLiter', { rp: formatRp(perLiter) })}</p>{/if}
						<div>
							<label class="field-label" for="f-odo">{t('fuel.odo')}</label>
							<input id="f-odo" class="input" type="number" inputmode="numeric" min="0" required bind:value={fuelOdo} />
						</div>
						<div>
							<label class="field-label" for="f-rcpt">Foto struk (opsional)</label>
							<input
								id="f-rcpt"
								class="input py-2"
								type="file"
								accept="image/*"
								capture="environment"
								onchange={(e) => (receiptFile = (e.currentTarget.files?.[0] ?? null))}
							/>
						</div>
						<button type="submit" class="btn btn-primary btn-lg w-full" disabled={fuelBusy}>
							{fuelBusy ? t('common.saving') : t('fuel.save')}
						</button>
					</form>
				{/if}

				{#if fuelLogs.length}
					<h2 class="section-title mt-2">{t('fuel.recent')}</h2>
					<ul class="card divide-y divide-line">
						{#each fuelLogs as f (f.id)}
							<li class="flex items-center justify-between gap-3 px-4 py-3 text-[13px]">
								<div class="min-w-0">
									<div class="font-bold">{fuelLabel(f.fuel_type)} · {formatNum(f.liters, 2)} L</div>
									<div class="text-xs text-mute">{formatDateTime(f.logged_at)} · {formatNum(f.odometer_km)} km</div>
								</div>
								<span class="shrink-0 font-bold tabular-nums">{formatRp(f.total_cost_rp)}</span>
							</li>
						{/each}
					</ul>
				{/if}
			{:else if tab === 'history'}
				<h2 class="section-title">{t('history.title')}</h2>
				<div class="grid grid-cols-2 gap-4">
					<div class="card p-4">
						<div class="label">{t('history.done')}</div>
						<div class="mt-2 text-2xl font-bold tabular-nums">{history.filter((x) => x.status === 'completed').length}</div>
					</div>
					<div class="card p-4">
						<div class="label">{t('history.totalKm')}</div>
						<div class="mt-2 text-2xl font-bold tabular-nums">{formatNum(totalKm)} km</div>
					</div>
				</div>
				{#if history.length === 0}
					<p class="card p-4 text-[13px] text-mute">{t('history.none')}</p>
				{:else}
					<ul class="card divide-y divide-line">
						{#each history as tr (tr.id)}
							<li class="flex items-center justify-between gap-3 px-4 py-3 text-[13px]">
								<div class="min-w-0">
									<div class="font-bold break-words">{tr.origin} → {tr.destination}</div>
									<div class="text-xs text-mute">{plateOf(tr.vehicle_id)} · {formatDateTime(tr.completed_at ?? tr.scheduled_departure)}</div>
								</div>
								<div class="flex shrink-0 flex-col items-end gap-1">
									<span class="badge badge-{statusTone(tr.status)}">{t(`st.${tr.status}`)}</span>
									{#if tr.distance_km != null}<span class="text-xs tabular-nums">{formatNum(tr.distance_km)} km</span>{/if}
								</div>
							</li>
						{/each}
					</ul>
				{/if}
			{:else}
				<section class="card">
					<div class="border-b border-line px-4 py-4">
						<div class="text-lg font-bold">{driver?.full_name ?? user.full_name}</div>
						<div class="text-[13px] text-mute">{user.email}</div>
					</div>
					<dl class="divide-y divide-line text-[13px]">
						<div class="flex justify-between gap-4 px-4 py-3">
							<dt class="text-mute">{t('profile.phone')}</dt>
							<dd>{driver?.phone_wa ?? '—'}</dd>
						</div>
						<div class="flex justify-between gap-4 px-4 py-3">
							<dt class="text-mute">{t('profile.sim')}</dt>
							<dd>{driver ? simLabel(driver.sim_type) : '—'}</dd>
						</div>
						<div class="flex justify-between gap-4 px-4 py-3">
							<dt class="text-mute">{t('profile.simExpiry')}</dt>
							<dd class={simDays !== null && simDays <= 30 ? 'font-bold text-warn' : ''}>{formatDate(driver?.sim_expiry)}</dd>
						</div>
						<div class="flex justify-between gap-4 px-4 py-3">
							<dt class="text-mute">{t('profile.vehicle')}</dt>
							<dd class="font-bold">{vehicle ? `${vehicle.plate_number} · ${vehicle.brand} ${vehicle.model}` : t('profile.none')}</dd>
						</div>
						<div class="flex items-center justify-between gap-4 px-4 py-3">
							<dt class="text-mute">{t('profile.gps')}</dt>
							<dd><span class="badge badge-warn">{t('profile.soon')}</span></dd>
						</div>
					</dl>
				</section>

				<form class="card flex flex-col gap-4 p-4" onsubmit={saveSettings}>
					<h2 class="section-title">{t('profile.settings')}</h2>
					<div>
						<label class="field-label" for="s-server">{t('profile.server')}</label>
						<input id="s-server" class="input" type="url" inputmode="url" required bind:value={settingsServer} />
					</div>
					<div>
						<span class="field-label">{t('profile.language')}</span>
						<div class="seg">
							<button type="button" class="seg-btn {i18n.locale === 'id' ? 'seg-btn-active' : ''}" onclick={() => setLocale('id')}>Indonesia</button>
							<button type="button" class="seg-btn {i18n.locale === 'en' ? 'seg-btn-active' : ''}" onclick={() => setLocale('en')}>English</button>
						</div>
					</div>
					<button type="submit" class="btn w-full">{t('common.save')}</button>
				</form>

				<button type="button" class="btn btn-danger btn-lg w-full" onclick={logout}>{t('profile.logout')}</button>
				<p class="text-center text-xs text-mute">{t('profile.version')} {APP_VERSION}</p>
			{/if}
		</main>

		<!-- ── Bottom navigation ── -->
		<nav
			class="fixed inset-x-0 bottom-0 z-30 grid grid-cols-4 border-t border-line bg-white pb-[env(safe-area-inset-bottom)]"
			aria-label="Main"
		>
			{#each [['trips', '▶'], ['fuel', '⛽'], ['history', '≡'], ['profile', '●']] as [key, glyph] (key)}
				<button
					type="button"
					class="flex min-h-[64px] flex-col items-center justify-center gap-1 text-xs {tab === key
						? 'border-t-2 border-brand-strong font-bold text-ink'
						: 'border-t-2 border-transparent text-mute'}"
					aria-current={tab === key ? 'page' : undefined}
					onclick={() => (tab = key as Tab)}
				>
					<span class="text-base leading-none" aria-hidden="true">{glyph}</span>
					{t(`nav.${key}`)}
					{#if key === 'trips' && active}<span class="sr-only">(1)</span>{/if}
				</button>
			{/each}
		</nav>

		<Sheet
			open={sheet !== null}
			title={sheet?.mode === 'complete' ? t('trips.finish') : t('trips.start')}
			onclose={() => (sheet = null)}
		>
			{#if sheet}
				<form class="flex flex-col gap-4" onsubmit={submitSheet}>
					{#if sheetError}<div class="notice notice-danger" role="alert">{sheetError}</div>{/if}
					<div class="text-[13px]">
						<div class="font-bold">{sheet.trip.origin} → {sheet.trip.destination}</div>
						<div class="text-mute">{plateOf(sheet.trip.vehicle_id)}</div>
					</div>
					<div>
						<label class="field-label" for="o-km">{sheet.mode === 'start' ? t('trips.startOdo') : t('trips.endOdo')}</label>
						<input id="o-km" class="input text-2xl font-bold" type="number" inputmode="numeric" min="0" required bind:value={odo} />
					</div>
					{#if sheet.mode === 'complete' && odo !== ''}
						<p class="text-[13px] text-mute tabular-nums">
							{t('trips.distance', { km: formatNum(Math.max(0, Number(odo) - (sheet.trip.start_odometer_km ?? 0))) })}
						</p>
					{/if}
					<button type="submit" class="btn btn-primary btn-lg w-full" disabled={sheetBusy}>
						{sheetBusy ? t('common.saving') : sheet.mode === 'start' ? t('trips.start') : t('trips.finish')}
					</button>
				</form>
			{/if}
		</Sheet>

		{#if toastMsg}
			<div
				class="fixed inset-x-4 bottom-[calc(80px+env(safe-area-inset-bottom))] z-40 border border-brand-strong bg-brand-soft px-4 py-3 text-center text-[13px] font-semibold"
				role="status"
				aria-live="polite"
			>
				{toastMsg}
			</div>
		{/if}
	</div>
{/if}
