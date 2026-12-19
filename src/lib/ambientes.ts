// Ramas de ambiente: qué rol tiene cada una y cuánto cuidado pide mezclar en ella.
import type { Pista } from './api';

export type Rol = 'main' | 'release' | 'develop' | 'integration';
type Nombrada = Pick<Pista, 'nombre' | 'remota'>;

const AMBIENTE: Record<Rol, string> = { main: 'prod', release: 'pre', develop: 'QA', integration: 'dev' };

const corto = (p: Nombrada) => (p.remota ? p.nombre.slice(p.nombre.indexOf('/') + 1) : p.nombre);

export function rolDe(p: Nombrada): Rol | null {
	const n = corto(p);
	if (n === 'main' || n === 'master') return 'main';
	if (n === 'release' || n.startsWith('release/') || n.startsWith('release-')) return 'release';
	return n === 'develop' || n === 'integration' ? n : null;
}

export function textoEtiqueta(p: Nombrada): string {
	const rol = rolDe(p);
	return rol ? `${p.nombre} · ${AMBIENTE[rol]}` : p.nombre;
}

/** Lo que hay que escribir para mezclar en `destino`; `null` si no hace falta. */
export function palabraDeConfirmacion(destino: Nombrada): string | null {
	const rol = rolDe(destino);
	if (rol === 'main') return corto(destino);
	return rol === 'release' ? 'release' : null;
}

/** Segundos de espera antes de poder aceptar una mezcla. */
export const esperaDeMezcla = (destino: Nombrada) => (palabraDeConfirmacion(destino) ? 5 : 3);
