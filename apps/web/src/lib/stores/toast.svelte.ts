export const toast = $state({ msg: '', kind: 'ok' as 'ok' | 'err' });

let timer: ReturnType<typeof setTimeout> | undefined;

export function notify(msg: string, kind: 'ok' | 'err' = 'ok'): void {
	toast.msg = msg;
	toast.kind = kind;
	clearTimeout(timer);
	timer = setTimeout(() => (toast.msg = ''), 3200);
}
