import type { Fila, Surco } from '../api';

export const ALTO_FILA = 28;
export const ANCHO_CARRIL = 16;
export const MAX_CARRILES_VISIBLES = 14;
const RADIO = 5;

// Paleta ZM (theme.css). Un color por carril, cíclico.
// Solo colores de la paleta ZM (cian, latón, verde, burdeos, azul Blue Note, humo).
const COLORES = ['#5ba3ae', '#b8924a', '#5e9c76', '#b5483f', '#1e5f9e', '#9aa0a6'];
const LATON = '#b8924a';
const CARBON = '#0b0b0c';
const CREMA = '#ede6d3';
const HUMO = '#9aa0a6';
const FUNDA = '#1b1e21';
const FUENTE_UI = 'Inter, system-ui, sans-serif';
const FUENTE_MONO = '"IBM Plex Mono", "JetBrains Mono", Consolas, monospace';
const FUENTE_TITULO = '"Cormorant Garamond", "Playfair Display", Georgia, serif';

export const colorCarril = (c: number) => COLORES[c % COLORES.length];

/** Fecha relativa corta: "ahora", "5 min", "3 h", "2 d", "4 sem", "3 m", "2 a". */
export function fechaRelativa(fechaSeg: number, ahoraMs = Date.now()): string {
	const s = Math.max(0, Math.floor(ahoraMs / 1000 - fechaSeg));
	if (s < 60) return 'ahora';
	if (s < 3600) return `${Math.floor(s / 60)} min`;
	if (s < 86400) return `${Math.floor(s / 3600)} h`;
	if (s < 86400 * 7) return `${Math.floor(s / 86400)} d`;
	if (s < 86400 * 30) return `${Math.floor(s / (86400 * 7))} sem`;
	if (s < 86400 * 365) return `${Math.floor(s / (86400 * 30))} m`;
	return `${Math.floor(s / (86400 * 365))} a`;
}

let cacheMax: { ref: Fila[]; len: number; max: number } | null = null;
function maxCarril(filas: Fila[]): number {
	if (cacheMax && cacheMax.ref === filas && cacheMax.len === filas.length) return cacheMax.max;
	let max = 0;
	for (const f of filas) {
		if (f.carril > max) max = f.carril;
		for (const a of f.carriles_activos) if (a > max) max = a;
		for (const c of f.conexiones) if (c.hacia_carril > max) max = c.hacia_carril;
	}
	cacheMax = { ref: filas, len: filas.length, max };
	return max;
}

/** Ancho en px de la zona del grafo (a la izquierda del texto). */
export function anchoGrafo(filas: Fila[]): number {
	return (Math.min(maxCarril(filas) + 1, MAX_CARRILES_VISIBLES) * ANCHO_CARRIL) + 12;
}

export const xCarril = (c: number) => 12 + c * ANCHO_CARRIL;

/** Índice de fila bajo una coordenada Y del canvas (o -1). */
export function filaEnY(y: number, scrollTop: number, total: number): number {
	const i = Math.floor((y + scrollTop) / ALTO_FILA);
	return i >= 0 && i < total ? i : -1;
}

export interface OpcionesDibujo {
	surcos: Surco[];
	filas: Fila[];
	desde: number;
	hasta: number;
	scrollTop: number;
	ancho: number;
	alto: number;
	dpr: number;
	seleccionado: string | null;
	ahoraMs?: number;
}

function recortar(ctx: CanvasRenderingContext2D, texto: string, max: number): string {
	if (max <= 0) return '';
	if (ctx.measureText(texto).width <= max) return texto;
	let lo = 0, hi = texto.length;
	while (lo < hi) {
		const mid = (lo + hi + 1) >> 1;
		if (ctx.measureText(texto.slice(0, mid) + '…').width <= max) lo = mid;
		else hi = mid - 1;
	}
	return texto.slice(0, lo) + '…';
}

export function dibujar(ctx: CanvasRenderingContext2D, o: OpcionesDibujo): void {
	const { surcos, filas, desde, hasta, scrollTop, ancho, alto, dpr } = o;
	ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
	ctx.clearRect(0, 0, ancho, alto);
	ctx.fillStyle = CARBON;
	ctx.fillRect(0, 0, ancho, alto);

	if (filas.length === 0) {
		ctx.fillStyle = HUMO;
		ctx.font = `italic 28px ${FUENTE_TITULO}`;
		ctx.textAlign = 'center';
		ctx.textBaseline = 'middle';
		ctx.fillText('Disco vacío', ancho / 2, alto / 2);
		ctx.textAlign = 'left';
		return;
	}

	const total = filas.length;
	const gAncho = anchoGrafo(filas);
	const yTop = (i: number) => i * ALTO_FILA - scrollTop;
	const ahora = o.ahoraMs ?? Date.now();

	// Fondo de la fila seleccionada
	// (se pinta antes que las líneas para que no las tape).
	for (let i = desde; i < hasta; i++) {
		const fila = filas[i];
		const s = surcos[fila.surco_idx];
		if (s && s.id === o.seleccionado) {
			ctx.fillStyle = FUNDA;
			ctx.fillRect(0, yTop(i), ancho, ALTO_FILA);
			ctx.fillStyle = colorCarril(fila.carril);
			ctx.fillRect(0, yTop(i), 2, ALTO_FILA);
		}
	}

	// Líneas del grafo, recortadas a su zona.
	ctx.save();
	ctx.beginPath();
	ctx.rect(0, 0, gAncho, alto);
	ctx.clip();
	ctx.lineWidth = 1.75;
	ctx.lineCap = 'round';

	for (let i = desde; i < hasta; i++) {
		const f = filas[i];
		const top = yTop(i);
		const mid = top + ALTO_FILA / 2;
		const bot = top + ALTO_FILA;
		const xC = xCarril(f.carril);

		// Verticales de carriles que cruzan.
		for (const c of f.carriles_activos) {
			ctx.strokeStyle = colorCarril(c);
			ctx.beginPath();
			ctx.moveTo(xCarril(c), top);
			ctx.lineTo(xCarril(c), bot);
			ctx.stroke();
		}

		// Carriles que llegaban por arriba (de la fila anterior): entran al círculo.
		if (i > 0) {
			const prev = filas[i - 1];
			const arriba = new Set<number>(prev.carriles_activos);
			for (const cx of prev.conexiones) arriba.add(cx.hacia_carril);
			const centro = new Set<number>(f.carriles_activos);
			for (const c of arriba) {
				if (centro.has(c)) continue;
				ctx.strokeStyle = colorCarril(c);
				ctx.beginPath();
				ctx.moveTo(xCarril(c), top);
				if (c === f.carril) ctx.lineTo(xC, mid);
				else ctx.bezierCurveTo(xCarril(c), mid - 4, xC, top + 2, xC, mid);
				ctx.stroke();
			}
		}

		// Conexiones hacia los padres: del círculo al borde inferior de la fila.
		ctx.save();
		for (const cx of f.conexiones) {
			const xH = xCarril(cx.hacia_carril);
			ctx.strokeStyle = colorCarril(cx.hacia_carril);
			// Padre fuera de la tanda: línea punteada que sale hacia abajo.
			ctx.setLineDash(cx.hacia_fila >= total ? [3, 3] : []);
			ctx.beginPath();
			ctx.moveTo(xC, mid);
			if (xH === xC) ctx.lineTo(xH, bot);
			else ctx.bezierCurveTo(xC, mid + 8, xH, mid + 2, xH, bot);
			ctx.stroke();
		}
		ctx.restore();
	}

	// Círculos encima de las líneas.
	for (let i = desde; i < hasta; i++) {
		const f = filas[i];
		const s = surcos[f.surco_idx];
		const x = xCarril(f.carril);
		const y = yTop(i) + ALTO_FILA / 2;
		const sel = !!s && s.id === o.seleccionado;
		ctx.beginPath();
		ctx.arc(x, y, sel ? RADIO + 1.5 : RADIO, 0, Math.PI * 2);
		ctx.fillStyle = sel ? CREMA : colorCarril(f.carril);
		ctx.fill();
		ctx.lineWidth = 2;
		ctx.strokeStyle = CARBON;
		ctx.stroke();
		if (f.conexiones.length > 1) {
			// Surco de mezcla: puntito central.
			ctx.beginPath();
			ctx.arc(x, y, 1.5, 0, Math.PI * 2);
			ctx.fillStyle = CARBON;
			ctx.fill();
		}
	}
	ctx.restore();

	// Texto a la derecha del grafo.
	ctx.textBaseline = 'middle';
	const xT = gAncho + 8;
	const wFecha = 48;
	const wAutor = Math.min(160, Math.max(0, (ancho - xT) * 0.25));
	const xFecha = ancho - 10;
	const xAutor = xFecha - wFecha - wAutor;
	for (let i = desde; i < hasta; i++) {
		const f = filas[i];
		const s = surcos[f.surco_idx];
		if (!s) continue;
		const y = yTop(i) + ALTO_FILA / 2;

		ctx.font = `13px ${FUENTE_UI}`;
		ctx.fillStyle = CREMA;
		ctx.textAlign = 'left';
		ctx.fillText(recortar(ctx, s.resumen, xAutor - xT - 12), xT, y);

		if (wAutor > 40) {
			ctx.font = `12px ${FUENTE_MONO}`;
			ctx.fillStyle = HUMO;
			ctx.fillText(recortar(ctx, s.autor || '(sin nombre)', wAutor - 8), xAutor, y);
		}
		ctx.textAlign = 'right';
		ctx.font = `12px ${FUENTE_MONO}`;
		ctx.fillStyle = LATON;
		ctx.fillText(fechaRelativa(s.fecha, ahora), xFecha, y);
		ctx.textAlign = 'left';
	}
}
