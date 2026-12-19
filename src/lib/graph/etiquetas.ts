import { textoEtiqueta } from '../ambientes';
import type { Pista } from '../api';

/** Agrupa pistas por surco (`punta`). Orden estable: actual, locales por nombre, remotas por nombre. */
export function etiquetasPorSurco(pistas: Pista[]): Map<string, Pista[]> {
	const rango = (p: Pista) => (p.actual ? 0 : p.remota ? 2 : 1);
	const orden = [...pistas].sort(
		(a, b) => rango(a) - rango(b) || (a.nombre < b.nombre ? -1 : a.nombre > b.nombre ? 1 : 0)
	);
	const mapa = new Map<string, Pista[]>();
	for (const p of orden) {
		const l = mapa.get(p.punta);
		if (l) l.push(p);
		else mapa.set(p.punta, [p]);
	}
	return mapa;
}

export interface RectEtiqueta {
	/** `null` en el chip «+N» de sobrante. */
	pista: Pista | null;
	x: number;
	ancho: number;
	/** Texto a pintar (puede venir recortado con «…» o ser «+N»). */
	texto: string;
	/** Pistas colapsadas en el chip «+N». */
	ocultas?: Pista[];
}

export const PADDING_CHIP = 6;
export const SEPARACION_CHIP = 4;
const ANCHO_MIN_TEXTO = 16;

/**
 * Coloca chips de izquierda a derecha desde `xInicio` sin pasar de `anchoMax`.
 * `anchoTexto` mide un texto (agnóstico del canvas). Si no cabe, recorta con «…»
 * y el resto se colapsa en un chip «+N».
 */
export function disponerEtiquetas(
	anchoTexto: (t: string) => number,
	pistas: Pista[],
	xInicio: number,
	anchoMax: number
): RectEtiqueta[] {
	const res: RectEtiqueta[] = [];
	if (pistas.length === 0 || anchoMax <= 0) return res;
	const limite = xInicio + anchoMax;
	const extra = PADDING_CHIP * 2;
	let x = xInicio;

	const chipMas = (n: number) => {
		const texto = `+${n}`;
		return { texto, ancho: anchoTexto(texto) + extra };
	};
	const recortar = (t: string, max: number) => {
		if (anchoTexto(t) <= max) return t;
		let lo = 0, hi = t.length;
		while (lo < hi) {
			const m = (lo + hi + 1) >> 1;
			if (anchoTexto(t.slice(0, m) + '…') <= max) lo = m;
			else hi = m - 1;
		}
		return lo > 0 ? t.slice(0, lo) + '…' : '';
	};

	for (let i = 0; i < pistas.length; i++) {
		const p = pistas[i];
		const restantes = pistas.length - i;
		const pideMas = restantes > 1 ? chipMas(restantes - 1) : null;
		const reservaMas = pideMas ? pideMas.ancho + SEPARACION_CHIP : 0;
		const completo = anchoTexto(textoEtiqueta(p)) + extra;

		// Cabe entero (y, si hay más, queda sitio para el +N).
		if (x + completo + reservaMas <= limite || (restantes === 1 && x + completo <= limite)) {
			res.push({ pista: p, x, ancho: completo, texto: textoEtiqueta(p) });
			x += completo + SEPARACION_CHIP;
			continue;
		}
		// Intenta recortarlo en el espacio que queda (reservando el +N).
		const disponible = limite - x - reservaMas - extra;
		if (res.length === 0 && disponible >= ANCHO_MIN_TEXTO) {
			const t = recortar(textoEtiqueta(p), disponible);
			if (t) {
				const ancho = anchoTexto(t) + extra;
				res.push({ pista: p, x, ancho, texto: t });
				x += ancho + SEPARACION_CHIP;
				continue;
			}
		}
		// No cabe: colapsa todo lo que queda en «+N».
		const ocultas = pistas.slice(i);
		const m = chipMas(ocultas.length);
		if (x + m.ancho <= limite) {
			res.push({ pista: null, x, ancho: m.ancho, texto: m.texto, ocultas });
		} else if (res.length > 0) {
			// Sin sitio ni para «+N»: lo cede al último chip colocado.
			const ult = res.pop()!;
			const todas = [...(ult.pista ? [ult.pista] : []), ...ocultas];
			const mm = chipMas(todas.length);
			res.push({ pista: null, x: ult.x, ancho: mm.ancho, texto: mm.texto, ocultas: todas });
		}
		break;
	}
	return res;
}
