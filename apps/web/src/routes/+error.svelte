<script lang="ts">
	import { page } from '$app/stores';
</script>

<div class="min-h-screen flex items-center justify-center bg-stone-50 p-6">
	<div class="max-w-md w-full bg-white border border-stone-200 rounded-xl p-6 text-center shadow-xs">
		<p class="text-xs font-semibold uppercase tracking-wider text-blue-700">Error {$page.status}</p>
		<h1 class="mt-2 text-2xl font-bold text-stone-900">Halaman tidak ditemukan</h1>
		<p class="mt-2 text-sm text-stone-600">{$page.error?.message || 'Periksa kembali alamat URL Anda.'}</p>
		<a
			href="/"
			class="mt-5 inline-flex items-center justify-center rounded-lg bg-blue-700 px-4 py-2 text-sm font-medium text-white hover:bg-blue-800"
		>
			Kembali ke Dashboard
		</a>
	</div>
</div>
