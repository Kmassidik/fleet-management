<script lang="ts">
	import { onMount } from 'svelte';
	import { apiRequest, formatRp, getToken, setToken, type AuthUser } from '$lib/api/client';
	import { dict, type Locale } from '$lib/i18n/dict';

	type Tab = 'board' | 'vehicles' | 'drivers' | 'trips' | 'compliance' | 'fuel' | 'iot';

	let locale = $state<Locale>('id');
	let t = $derived(dict[locale]);

	let user = $state<AuthUser | null>(null);
	let activeTab = $state<Tab>('board');
	let busy = $state(false);
	let errorMsg = $state('');

	let email = $state('');
	let password = $state('');

	let board = $state<any>(null);
	let vehicles = $state<any[]>([]);
	let drivers = $state<any[]>([]);
	let trips = $state<any[]>([]);
	let compliance = $state<any>(null);
	let fuelLogs = $state<any[]>([]);
	let analytics = $state<any>(null);
	let iotStatus = $state<any>(null);

	async function loadAll() {
		busy = true;
		errorMsg = '';
		try {
			const [b, v, d, tr, c, f, iot] = await Promise.all([
				apiRequest('/api/board/live'),
				apiRequest<{ vehicles: any[] }>('/api/vehicles'),
				apiRequest<{ drivers: any[] }>('/api/drivers'),
				apiRequest<{ trips: any[] }>('/api/trips'),
				apiRequest('/api/compliance/alerts'),
				apiRequest<{ fuel_logs: any[] }>('/api/fuel'),
				apiRequest('/api/iot/status')
			]);
			board = b;
			vehicles = v.vehicles || [];
			drivers = d.drivers || [];
			trips = tr.trips || [];
			compliance = c;
			fuelLogs = f.fuel_logs || [];
			iotStatus = iot;
			if (user?.role === 'admin' || user?.role === 'dispatcher') {
				analytics = await apiRequest('/api/analytics/costs');
			}
		} catch (e: any) {
			errorMsg = e.message || 'Gagal memuat data';
		} finally {
			busy = false;
		}
	}

	async function handleLogin(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		errorMsg = '';
		try {
			const res = await apiRequest<{ user: AuthUser; token: string }>('/api/auth/login', {
				method: 'POST',
				body: JSON.stringify({ email, password })
			});
			setToken(res.token);
			user = res.user;
			await loadAll();
		} catch (err: any) {
			errorMsg = err.message || 'Login gagal';
		} finally {
			busy = false;
		}
	}

	function handleLogout() {
		setToken(null);
		user = null;
	}

	onMount(async () => {
		if (getToken()) {
			try {
				const res = await apiRequest<{ user: AuthUser }>('/api/auth/me');
				user = res.user;
				await loadAll();
			} catch {
				setToken(null);
			}
		}
	});
</script>

{#if !user}
	<div class="min-h-screen flex items-center justify-center bg-stone-50 p-4">
		<div class="w-full max-w-sm bg-white border border-stone-200 rounded-xl p-6 shadow-xs">
			<div class="flex items-center justify-between">
				<span class="text-lg font-bold tracking-tight text-stone-900">{t.brand}</span>
				<button
					type="button"
					onclick={() => (locale = locale === 'id' ? 'en' : 'id')}
					class="text-xs font-medium px-2 py-1 rounded border border-stone-200 hover:bg-stone-100"
				>
					{locale.toUpperCase()}
				</button>
			</div>
			<h1 class="mt-4 text-xl font-semibold text-stone-900">{t.loginTitle}</h1>
			<p class="mt-1 text-xs text-stone-500">{t.loginSub}</p>

			{#if errorMsg}
				<div class="mt-3 rounded-lg bg-red-50 border border-red-200 px-3 py-2 text-xs text-red-700">
					{errorMsg}
				</div>
			{/if}

			<form class="mt-4 space-y-3" onsubmit={handleLogin}>
				<div>
					<label class="block text-xs font-medium text-stone-700" for="email">{t.email}</label>
					<input
						id="email"
						type="email"
						required
						bind:value={email}
						class="mt-1 w-full rounded-lg border border-stone-300 px-3 py-2 text-sm focus:border-blue-600 focus:outline-none"
						placeholder="admin@fleet.id"
					/>
				</div>
				<div>
					<label class="block text-xs font-medium text-stone-700" for="password">{t.password}</label>
					<input
						id="password"
						type="password"
						required
						bind:value={password}
						class="mt-1 w-full rounded-lg border border-stone-300 px-3 py-2 text-sm focus:border-blue-600 focus:outline-none"
					/>
				</div>
				<button
					type="submit"
					disabled={busy}
					class="w-full rounded-lg bg-blue-700 py-2 text-sm font-medium text-white hover:bg-blue-800 disabled:opacity-50"
				>
					{busy ? '...' : t.signIn}
				</button>
			</form>
		</div>
	</div>
{:else}
	<div class="min-h-screen bg-stone-50 flex flex-col md:flex-row">
		<!-- Compact Sidebar -->
		<aside class="w-full md:w-48 lg:w-56 md:sticky md:top-0 md:h-screen md:overflow-y-auto shrink-0 bg-white border-b md:border-b-0 md:border-r border-stone-200 p-3 flex flex-col justify-between gap-2">
			<div>
				<div class="flex items-center justify-between px-2 py-1">
					<div>
						<div class="text-base font-bold text-stone-900">{t.brand}</div>
						<div class="text-[11px] text-stone-500">{t.subtitle}</div>
					</div>
					<button
						type="button"
						onclick={() => (locale = locale === 'id' ? 'en' : 'id')}
						class="min-h-[44px] min-w-[44px] md:min-h-0 md:min-w-0 inline-flex items-center justify-center text-[11px] font-semibold px-2 py-1 rounded border border-stone-200 hover:bg-stone-100"
					>
						{locale.toUpperCase()}
					</button>
				</div>

				<nav class="mt-3 flex md:flex-col gap-1 overflow-x-auto">
					{#each Object.entries(t.tabs) as [key, label]}
						<button
							type="button"
							onclick={() => (activeTab = key as Tab)}
							class="min-h-[44px] md:min-h-0 flex items-center whitespace-nowrap text-left px-3 py-2 rounded-lg text-xs font-medium transition {activeTab === key
								? 'bg-blue-700 text-white'
								: 'text-stone-700 hover:bg-stone-100'}"
						>
							{label}
							{#if key === 'iot'}
								<span class="ml-2 text-[10px] px-2 py-1 rounded bg-amber-100 text-amber-800">Soon</span>
							{/if}
						</button>
					{/each}
				</nav>
			</div>

			<div class="flex items-center justify-between md:block border-t border-stone-200 pt-2 md:pt-3 px-2">
				<div class="min-w-0">
					<div class="text-xs font-medium text-stone-900 truncate">{user.full_name}</div>
					<div class="text-[11px] text-stone-500 uppercase">{user.role}</div>
				</div>
				<button
					type="button"
					onclick={handleLogout}
					class="min-h-[44px] min-w-[44px] md:min-h-0 md:min-w-0 inline-flex items-center justify-center md:justify-start md:mt-2 md:w-full text-xs text-red-600 hover:underline"
				>
					{t.logout}
				</button>
			</div>
		</aside>

		<!-- Main Content -->
		<main class="flex-1 p-4 md:p-6 max-w-6xl w-full mx-auto">
			{#if errorMsg}
				<div class="mb-4 rounded-lg bg-red-50 border border-red-200 px-3 py-2 text-xs text-red-700">
					{errorMsg}
				</div>
			{/if}

			{#if activeTab === 'board'}
				<div class="grid grid-cols-2 lg:grid-cols-4 gap-3">
					<div class="bg-white border border-stone-200 rounded-xl p-4">
						<div class="text-xs text-stone-500">{t.available}</div>
						<div class="mt-1 text-2xl font-bold text-emerald-700">{board?.summary?.available ?? 0}</div>
					</div>
					<div class="bg-white border border-stone-200 rounded-xl p-4">
						<div class="text-xs text-stone-500">{t.onTrip}</div>
						<div class="mt-1 text-2xl font-bold text-blue-700">{board?.summary?.on_trip ?? 0}</div>
					</div>
					<div class="bg-white border border-stone-200 rounded-xl p-4">
						<div class="text-xs text-stone-500">{t.maintenance}</div>
						<div class="mt-1 text-2xl font-bold text-amber-600">{board?.summary?.maintenance ?? 0}</div>
					</div>
					<div class="bg-white border border-stone-200 rounded-xl p-4">
						<div class="text-xs text-stone-500">{t.activeTrips}</div>
						<div class="mt-1 text-2xl font-bold text-stone-900">{board?.summary?.active_trips ?? 0}</div>
					</div>
				</div>

				{#if analytics}
					<div class="mt-4 grid grid-cols-1 md:grid-cols-3 gap-3">
						<div class="bg-white border border-stone-200 rounded-xl p-4">
							<div class="text-xs text-stone-500">Total Biaya BBM</div>
							<div class="mt-1 text-xl font-bold text-stone-900">{formatRp(analytics.fuel_cost_rp)}</div>
						</div>
						<div class="bg-white border border-stone-200 rounded-xl p-4">
							<div class="text-xs text-stone-500">Biaya Servis & Pajak/KIR</div>
							<div class="mt-1 text-xl font-bold text-stone-900">
								{formatRp((analytics.maintenance_cost_rp || 0) + (analytics.tax_kir_cost_rp || 0))}
							</div>
						</div>
						<div class="bg-white border border-stone-200 rounded-xl p-4">
							<div class="text-xs text-stone-500">Efisiensi Armada</div>
							<div class="mt-1 text-xl font-bold text-blue-700">
								{analytics.efficiency?.km_per_liter ?? 0} km/L · {formatRp(analytics.efficiency?.rp_per_km ?? 0)}/km
							</div>
						</div>
					</div>
				{/if}
			{:else if activeTab === 'vehicles'}
				<div class="bg-white border border-stone-200 rounded-xl overflow-hidden">
					<div class="px-4 py-3 border-b border-stone-200 flex items-center justify-between">
						<h2 class="text-sm font-semibold">Daftar Kendaraan ({vehicles.length})</h2>
					</div>
					{#if vehicles.length === 0}
						<p class="p-4 text-xs text-stone-500">{locale === 'id' ? 'Belum ada data kendaraan.' : 'No data.'}</p>
					{:else}
						<div class="overflow-x-auto max-h-[70vh] overflow-y-auto">
							<table class="w-full text-xs text-left">
								<thead class="sticky top-0 z-10 bg-stone-50 text-stone-500 uppercase">
									<tr>
										<th class="px-4 py-2">Plat Nomor</th>
										<th class="px-4 py-2">Unit</th>
										<th class="px-4 py-2">Jenis</th>
										<th class="px-4 py-2">Odometer</th>
										<th class="px-4 py-2">Status</th>
									</tr>
								</thead>
								<tbody class="divide-y divide-stone-100">
									{#each vehicles as v}
										<tr>
											<td class="px-4 py-2 font-semibold max-w-[160px] truncate">{v.plate_number}</td>
											<td class="px-4 py-2 max-w-[200px] truncate">{v.brand} {v.model} ({v.year})</td>
											<td class="px-4 py-2 uppercase">{v.vehicle_type}</td>
											<td class="px-4 py-2">{v.odometer_km.toLocaleString('id-ID')} km</td>
											<td class="px-4 py-2"><span class="px-2 py-1 rounded bg-stone-100">{v.status}</span></td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</div>
			{:else if activeTab === 'drivers'}
				<div class="bg-white border border-stone-200 rounded-xl overflow-hidden">
					<div class="px-4 py-3 border-b border-stone-200">
						<h2 class="text-sm font-semibold">Daftar Sopir ({drivers.length})</h2>
					</div>
					{#if drivers.length === 0}
						<p class="p-4 text-xs text-stone-500">{locale === 'id' ? 'Belum ada data sopir.' : 'No data.'}</p>
					{:else}
						<div class="overflow-x-auto max-h-[70vh] overflow-y-auto">
							<table class="w-full text-xs text-left">
								<thead class="sticky top-0 z-10 bg-stone-50 text-stone-500 uppercase">
									<tr>
										<th class="px-4 py-2">Nama</th>
										<th class="px-4 py-2">WhatsApp</th>
										<th class="px-4 py-2">SIM</th>
										<th class="px-4 py-2">Masa Berlaku</th>
										<th class="px-4 py-2">Status</th>
									</tr>
								</thead>
								<tbody class="divide-y divide-stone-100">
									{#each drivers as d}
										<tr>
											<td class="px-4 py-2 font-semibold max-w-[200px] truncate">{d.full_name}</td>
											<td class="px-4 py-2 max-w-[160px] truncate">{d.phone_wa}</td>
											<td class="px-4 py-2 uppercase">{d.sim_type}</td>
											<td class="px-4 py-2">{d.sim_expiry}</td>
											<td class="px-4 py-2">{d.status}</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</div>
			{:else if activeTab === 'trips'}
				<div class="bg-white border border-stone-200 rounded-xl overflow-hidden">
					<div class="px-4 py-3 border-b border-stone-200">
						<h2 class="text-sm font-semibold">Perjalanan & Dispatch ({trips.length})</h2>
					</div>
					{#if trips.length === 0}
						<p class="p-4 text-xs text-stone-500">{locale === 'id' ? 'Belum ada data perjalanan.' : 'No data.'}</p>
					{:else}
						<div class="overflow-x-auto max-h-[70vh] overflow-y-auto">
							<table class="w-full text-xs text-left">
								<thead class="sticky top-0 z-10 bg-stone-50 text-stone-500 uppercase">
									<tr>
										<th class="px-4 py-2">Rute</th>
										<th class="px-4 py-2">Status</th>
										<th class="px-4 py-2">Jarak</th>
									</tr>
								</thead>
								<tbody class="divide-y divide-stone-100">
									{#each trips as tr}
										<tr>
											<td class="px-4 py-2 font-medium max-w-[240px] truncate">{tr.origin} → {tr.destination}</td>
											<td class="px-4 py-2">{tr.status}</td>
											<td class="px-4 py-2">{tr.distance_km ?? '-'} km</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</div>
			{:else if activeTab === 'compliance'}
				<div class="bg-white border border-stone-200 rounded-xl p-4">
					<h2 class="text-sm font-semibold">Pengingat STNK, KIR, Asuransi & SIM</h2>
					<div class="mt-3 flex flex-wrap gap-2 text-xs">
						<span class="px-2 py-1 rounded bg-red-50 text-red-700 font-medium">Expired: {compliance?.summary?.expired ?? 0}</span>
						<span class="px-2 py-1 rounded bg-amber-50 text-amber-700 font-medium">≤ 30 Hari: {compliance?.summary?.due_soon ?? 0}</span>
						<span class="px-2 py-1 rounded bg-emerald-50 text-emerald-700 font-medium">Aman: {compliance?.summary?.valid ?? 0}</span>
					</div>
					{#if !compliance?.alerts?.length}
						<p class="mt-3 text-xs text-stone-500">{locale === 'id' ? 'Belum ada data pengingat.' : 'No data.'}</p>
					{/if}
				</div>
			{:else if activeTab === 'fuel'}
				<div class="bg-white border border-stone-200 rounded-xl p-4">
					<h2 class="text-sm font-semibold">Catatan BBM ({fuelLogs.length})</h2>
					{#if fuelLogs.length === 0}
						<p class="mt-3 text-xs text-stone-500">{locale === 'id' ? 'Belum ada data BBM.' : 'No data.'}</p>
					{:else}
						<div class="mt-3 space-y-2 text-xs">
							{#each fuelLogs as f}
								<div class="flex justify-between gap-2 border-b border-stone-100 pb-2">
									<span class="uppercase font-medium truncate">{f.fuel_type} · {f.liters} L</span>
									<span class="font-semibold shrink-0">{formatRp(f.total_cost_rp)}</span>
								</div>
							{/each}
						</div>
					{/if}
				</div>
			{:else if activeTab === 'iot'}
				<div class="bg-white border border-amber-200 rounded-xl p-6 max-w-xl">
					<span class="inline-block text-xs font-semibold px-2.5 py-1 rounded-full bg-amber-100 text-amber-800">
						{t.iotSoon}
					</span>
					<h2 class="mt-3 text-lg font-bold text-stone-900">
						{iotStatus?.hardware || 'LilyGO TTGO T-A7670G R2'}
					</h2>
					<p class="mt-2 text-sm text-stone-600">{t.iotDesc}</p>
					<p class="mt-3 text-xs font-mono text-stone-500">
						NATS Subject: {iotStatus?.subject_prefix || 'fleet.gps.<device_id>'}
					</p>
				</div>
			{/if}
		</main>
	</div>
{/if}
