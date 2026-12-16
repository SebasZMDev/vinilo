import type { Pista } from '../api';

/** Movimiento mínimo (px) para que un gesto cuente como arrastre y no como clic. */
export const UMBRAL_ARRASTRE = 5;

/** Solo las pistas locales se arrastran (no las remotas ni el chip «+N»). */
export function puedeArrastrar(pista: Pista | null | undefined): pista is Pista {
	return !!pista && !pista.remota;
}

/** Destino válido: pista local y distinta del origen. */
export function destinoValido(origen: Pista, destino: Pista | null | undefined): destino is Pista {
	return !!destino && !destino.remota && destino.nombre !== origen.nombre;
}

export type EstadoArrastre =
	| { fase: 'ninguno' }
	| { fase: 'posible'; origen: Pista; x0: number; y0: number }
	| { fase: 'arrastrando'; origen: Pista; x: number; y: number }
	| { fase: 'soltado'; origen: Pista; destino: Pista }
	| { fase: 'cancelado' };

export const REPOSO: EstadoArrastre = { fase: 'ninguno' };

/** pointerdown sobre un chip: solo pasa a `posible` si la pista se puede arrastrar. */
export function presionar(origen: Pista | null | undefined, x: number, y: number): EstadoArrastre {
	return puedeArrastrar(origen) ? { fase: 'posible', origen, x0: x, y0: y } : REPOSO;
}

/** pointermove: pasa a `arrastrando` al superar el umbral; ya arrastrando, sigue el cursor. */
export function mover(e: EstadoArrastre, x: number, y: number): EstadoArrastre {
	if (e.fase === 'posible') {
		return Math.hypot(x - e.x0, y - e.y0) >= UMBRAL_ARRASTRE ? { fase: 'arrastrando', origen: e.origen, x, y } : e;
	}
	if (e.fase === 'arrastrando') return { ...e, x, y };
	return e;
}

/**
 * pointerup: si estaba arrastrando sobre un destino válido queda `soltado`;
 * arrastrando sobre otra cosa, `cancelado`; sin pasar el umbral, `ninguno` (era un clic).
 */
export function soltar(e: EstadoArrastre, destino: Pista | null | undefined): EstadoArrastre {
	if (e.fase === 'arrastrando') {
		return destinoValido(e.origen, destino) ? { fase: 'soltado', origen: e.origen, destino } : { fase: 'cancelado' };
	}
	return REPOSO;
}

/** Escape: cancela un arrastre posible o en curso. */
export function cancelar(e: EstadoArrastre): EstadoArrastre {
	return e.fase === 'posible' || e.fase === 'arrastrando' ? { fase: 'cancelado' } : e;
}

/** Velocidad de auto-scroll (px por fotograma, con signo) según la cercanía del cursor a los bordes. */
export function velocidadAutoscroll(y: number, alto: number, borde = 36, maxima = 14): number {
	if (alto <= 0) return 0;
	if (y < borde) return -Math.ceil(maxima * Math.min(1, (borde - y) / borde));
	if (y > alto - borde) return Math.ceil(maxima * Math.min(1, (y - (alto - borde)) / borde));
	return 0;
}
