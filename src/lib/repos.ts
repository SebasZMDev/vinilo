// Lista de repos del usuario. Solo rutas; nunca nada más.

const CLAVE = 'vinilo.repos';

export interface Almacen {
	getItem(clave: string): string | null;
	setItem(clave: string, valor: string): void;
}

/** Separadores a `/`, sin barras finales (salvo la raíz `D:/` o `/`). */
export function normalizar(ruta: string): string {
	let r = ruta.trim().replace(/\\/g, '/').replace(/\/{2,}/g, '/');
	while (r.length > 1 && r.endsWith('/') && !/^[A-Za-z]:\/$/.test(r)) r = r.slice(0, -1);
	return r;
}

const clave = (ruta: string) => normalizar(ruta).toLowerCase();

export function agregarRepo(lista: string[], ruta: string): string[] {
	const n = normalizar(ruta);
	if (!n) return [...lista];
	if (lista.some((r) => clave(r) === clave(n))) return [...lista];
	return [...lista, n];
}

export function quitarRepo(lista: string[], ruta: string): string[] {
	const k = clave(ruta);
	return lista.filter((r) => clave(r) !== k);
}

function almacenPorDefecto(): Almacen | null {
	try {
		return typeof localStorage === 'undefined' ? null : localStorage;
	} catch {
		return null;
	}
}

export function cargarLista(almacen: Almacen | null = almacenPorDefecto()): string[] {
	try {
		const crudo = almacen?.getItem(CLAVE);
		if (!crudo) return [];
		const v: unknown = JSON.parse(crudo);
		if (!Array.isArray(v)) return [];
		return v.filter((x): x is string => typeof x === 'string');
	} catch {
		return [];
	}
}

export function guardarLista(lista: string[], almacen: Almacen | null = almacenPorDefecto()): void {
	try {
		almacen?.setItem(CLAVE, JSON.stringify(lista.filter((x) => typeof x === 'string')));
	} catch {
		// almacenamiento lleno o bloqueado: la lista sigue viva en memoria
	}
}
