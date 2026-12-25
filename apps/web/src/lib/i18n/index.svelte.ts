import { dict, type Locale } from './dict';

function initial(): Locale {
	try {
		const saved = localStorage.getItem('fleet_locale');
		return saved === 'en' ? 'en' : 'id';
	} catch {
		return 'id';
	}
}

export const i18n = $state({ locale: initial() as Locale });

export function toggleLocale(): void {
	i18n.locale = i18n.locale === 'id' ? 'en' : 'id';
	try {
		localStorage.setItem('fleet_locale', i18n.locale);
	} catch {
		/* ignore */
	}
}

export function t(key: string): string {
	return dict[i18n.locale][key] ?? dict.id[key] ?? key.split('.').pop()!.replace(/_/g, ' ');
}

export function tf(key: string, vars: Record<string, string | number>): string {
	return Object.entries(vars).reduce((s, [k, v]) => s.replaceAll(`{${k}}`, String(v)), t(key));
}
