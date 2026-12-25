<script lang="ts">
	import { page } from '$app/stores';
</script>

<div class="flex min-h-screen flex-col bg-panel">
	<div class="banner">FLEETOS · CONTROL PANEL</div>
	<div class="flex flex-1 items-center justify-center p-4">
		<div class="card w-full max-w-md p-6">
			<p class="label">Error {$page.status}</p>
			<h1 class="mt-2 text-xl font-bold">Halaman tidak ditemukan</h1>
			<p class="mt-2 text-[13px] text-mute">{$page.error?.message || 'Periksa lagi alamat URL-nya.'}</p>
			<a href="/" class="btn btn-primary mt-6">Kembali ke panel</a>
		</div>
	</div>
</div>
