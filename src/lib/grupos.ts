// Grupos a mano para el panel de discos. Solo nombres y rutas.
import { normalizar, type Almacen } from './repos';

const CLAVE = 'vinilo.grupos';

export interface Grupos {
	grupos: string[];
	/** Clave de la ruta → nombre del grupo. */
	asignado: Record<string, string>;
	plegados: string[];
}

export interface Seccion {
	/** `null`: los repos sin grupo. */
	nombre: string | null;
	repos: string[];
	plegado: boolean;
}

export const sinGrupos = (): Grupos => ({ grupos: [], asignado: {}, plegados: [] });

const clave = (ruta: string) => normalizar(ruta).toLowerCase();

export function crearGrupo(e: Grupos, nombre: string): Grupos {
	const n = nombre.trim();
	if (!n || e.grupos.some((g) => g.toLowerCase() === n.toLowerCase())) return e;
	return { ...e, grupos: [...e.grupos, n] };
}

export function moverRepo(e: Grupos, ruta: string, grupo: string | null): Grupos {
	const asignado = { ...e.asignado };
	if (grupo === null) delete asignado[clave(ruta)];
	else asignado[clave(ruta)] = grupo;
	return { ...e, asignado };
}

export function borrarGrupo(e: Grupos, nombre: string): Grupos {
	return {
		grupos: e.grupos.filter((g) => g !== nombre),
		asignado: Object.fromEntries(Object.entries(e.asignado).filter(([, g]) => g !== nombre)),
		plegados: e.plegados.filter((g) => g !== nombre)
	};
}

export function plegar(e: Grupos, nombre: string): Grupos {
	const plegados = e.plegados.includes(nombre) ? e.plegados.filter((g) => g !== nombre) : [...e.plegados, nombre];
	return { ...e, plegados };
}

/** Secciones a pintar: cada grupo en su orden y al final los sueltos. */
export function agrupar(repos: string[], e: Grupos): Seccion[] {
	const de = (ruta: string) => e.asignado[clave(ruta)] ?? null;
	const secciones: Seccion[] = e.grupos.map((nombre) => ({
		nombre,
		repos: repos.filter((r) => de(r) === nombre),
		plegado: e.plegados.includes(nombre)
	}));
	const sueltos = repos.filter((r) => !e.grupos.includes(de(r) ?? ''));
	if (sueltos.length > 0 || secciones.length === 0) secciones.push({ nombre: null, repos: sueltos, plegado: false });
	return secciones;
}

export function cargarGrupos(almacen: Almacen | null = globalThis.localStorage ?? null): Grupos {
	try {
		const v = JSON.parse(almacen?.getItem(CLAVE) ?? 'null') as Partial<Grupos> | null;
		if (!v || !Array.isArray(v.grupos)) return sinGrupos();
		return { grupos: v.grupos, asignado: v.asignado ?? {}, plegados: v.plegados ?? [] };
	} catch {
		return sinGrupos();
	}
}

export function guardarGrupos(e: Grupos, almacen: Almacen | null = globalThis.localStorage ?? null): void {
	try {
		almacen?.setItem(CLAVE, JSON.stringify(e));
	} catch {
		// almacenamiento lleno o bloqueado: siguen vivos en memoria
	}
}
