import type { Pista } from './api';

/** A qué se puede cambiar: las locales (menos la actual) y las remotas que aún no tienen local. */
export function destinosDeCambio(pistas: Pista[]): Pista[] {
	const locales = new Set(pistas.filter((p) => !p.remota).map((p) => p.nombre));
	return pistas.filter((p) => (p.remota ? !locales.has(p.nombre.slice(p.nombre.indexOf('/') + 1)) : !p.actual));
}
