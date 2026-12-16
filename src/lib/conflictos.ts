// Lógica pura de la resolución de conflictos: sin red ni DOM, fácil de probar.
import type { Trozo } from './api';

/** Lo que se decidió para un bloque en conflicto. */
export type Decision = 'nuestro' | 'suyo' | 'ambos' | { editado: string };

type Bloque = Extract<Trozo, { tipo: 'conflicto' }>;

/** Salto de línea que usa el bloque: CRLF si aparece alguno, si no LF. */
function saltoDe(trozo: Bloque): string {
	return trozo.nuestro.includes('\r\n') || trozo.suyo.includes('\r\n') ? '\r\n' : '\n';
}

/** Texto que queda en el archivo por este bloque según la decisión. */
export function resultadoDeBloque(trozo: Bloque, decision: Decision): string {
	if (decision === 'nuestro') return trozo.nuestro;
	if (decision === 'suyo') return trozo.suyo;
	if (decision === 'ambos') {
		const falta = trozo.nuestro !== '' && trozo.suyo !== '' && !trozo.nuestro.endsWith('\n');
		return trozo.nuestro + (falta ? saltoDe(trozo) : '') + trozo.suyo;
	}
	return decision.editado;
}

/** Índices (dentro de `trozos`) de los bloques en conflicto que aún no tienen decisión. */
export function bloquesSinDecidir(trozos: Trozo[], decisiones: (Decision | undefined)[]): number[] {
	const pendientes: number[] = [];
	let n = 0;
	trozos.forEach((t, i) => {
		if (t.tipo !== 'conflicto') return;
		if (decisiones[n] === undefined) pendientes.push(i);
		n++;
	});
	return pendientes;
}

/** Archivo final: comunes y bloques en orden. `decisiones[k]` es la del k-ésimo bloque en conflicto. */
export function componerArchivo(trozos: Trozo[], decisiones: (Decision | undefined)[]): string {
	let n = 0;
	let texto = '';
	for (const t of trozos) {
		if (t.tipo === 'comun') {
			texto += t.texto;
			continue;
		}
		const d = decisiones[n++];
		if (d === undefined) throw new Error('Hay bloques sin decidir.');
		texto += resultadoDeBloque(t, d);
	}
	return texto;
}
