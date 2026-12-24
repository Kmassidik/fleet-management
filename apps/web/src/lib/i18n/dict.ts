export type Locale = 'id' | 'en';

export const dict = {
	id: {
		brand: 'FleetOS',
		subtitle: 'Operasional Armada & Biaya',
		loginTitle: 'Masuk ke FleetOS',
		loginSub: 'Kelola kendaraan, sopir, surat jalan, STNK/KIR, dan biaya BBM.',
		email: 'Email',
		password: 'Kata Sandi',
		signIn: 'Masuk',
		logout: 'Keluar',
		tabs: {
			board: 'Ringkasan',
			vehicles: 'Kendaraan',
			drivers: 'Sopir',
			trips: 'Perjalanan',
			compliance: 'STNK & KIR',
			fuel: 'BBM & Biaya',
			iot: 'GPS IoT'
		},
		available: 'Tersedia',
		onTrip: 'Sedang Jalan',
		maintenance: 'Di Bengkel',
		activeTrips: 'Trip Aktif',
		iotSoon: 'Segera Hadir',
		iotDesc: 'Integrasi tracker GPS hardware LilyGO TTGO T-A7670G R2 (4G LTE + NATS JetStream) sedang disiapkan untuk fase berikutnya.'
	},
	en: {
		brand: 'FleetOS',
		subtitle: 'Fleet Operations & Cost Control',
		loginTitle: 'Sign in to FleetOS',
		loginSub: 'Manage vehicles, drivers, trips, compliance, and fuel costs.',
		email: 'Email',
		password: 'Password',
		signIn: 'Sign In',
		logout: 'Sign Out',
		tabs: {
			board: 'Overview',
			vehicles: 'Vehicles',
			drivers: 'Drivers',
			trips: 'Trips',
			compliance: 'Compliance',
			fuel: 'Fuel & Costs',
			iot: 'GPS IoT'
		},
		available: 'Available',
		onTrip: 'On Trip',
		maintenance: 'In Workshop',
		activeTrips: 'Active Trips',
		iotSoon: 'Coming Soon',
		iotDesc: 'Hardware GPS tracker integration for LilyGO TTGO T-A7670G R2 (4G LTE + NATS JetStream) is scheduled for the next milestone.'
	}
} as const;
