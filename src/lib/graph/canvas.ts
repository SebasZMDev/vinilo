import type { Fila, PerfilGitlab, Pista, Surco } from '../api';
import { disponerEtiquetas, etiquetasPorSurco } from './etiquetas';

export const ALTO_FILA = 30;
export const ANCHO_CARRIL = 24;
export const MAX_CARRILES_VISIBLES = 14;
/** Radio de los círculos del grafo (con foto o con la inicial del autor). */
const RADIO_FOTO = 11;

/** Clave con la que se busca el perfil de un autor (el email del surco, en minúsculas). */
export const claveAutor = (email: string) => email.trim().toLowerCase();

const imagenes = new Map<string, HTMLImageElement | 'error'>();
const cargandoImagen = new Set<string>();

/** Foto ya descargada, o `null` si aún no llega (en ese caso la pide y avisa con `alListo`). */
export function imagenDeAvatar(url: string, alListo: () => void): HTMLImageElement | null {
	if (!url) return null;
	const guardada = imagenes.get(url);
	if (guardada === 'error') return null;
	if (guardada) return guardada;
	if (!cargandoImagen.has(url) && typeof Image !== 'undefined') {
		cargandoImagen.add(url);
		const img = new Image();
		img.onload = () => {
			cargandoImagen.delete(url);
			imagenes.set(url, img);
			alListo();
		};
		img.onerror = () => {
			cargandoImagen.delete(url);
			imagenes.set(url, 'error');
		};
		img.src = url;
	}
	return null;
}

// Paleta ZM (theme.css). Color fijo por rama principal; si no hay, uno por carril, cíclico.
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

const COLOR_ROL: Record<string, string> = { main: '#b5483f', release: '#b8924a', develop: '#5e9c76', integration: '#5ba3ae' };
/** Con ramas principales, las demás solo usan azul y gris. */
const COLORES_RESTO = ['#1e5f9e', '#9aa0a6'];
let roles: string[] = [];

export const colorCarril = (c: number) => {
	if (roles.length === 0) return COLORES[c % COLORES.length];
	return c < roles.length ? COLOR_ROL[roles[c]] : COLORES_RESTO[(c - roles.length) % COLORES_RESTO.length];
};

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

let cacheEtiquetas: { ref: Pista[]; mapa: Map<string, Pista[]> } | null = null;
function mapaEtiquetas(pistas: Pista[]): Map<string, Pista[]> {
	if (cacheEtiquetas && cacheEtiquetas.ref === pistas) return cacheEtiquetas.mapa;
	const mapa = etiquetasPorSurco(pistas);
	cacheEtiquetas = { ref: pistas, mapa };
	return mapa;
}

/** Zona de una etiqueta dibujada, en coordenadas de canvas (para hit-test y arrastre). */
export interface ZonaEtiqueta {
	fila: number;
	x: number;
	y: number;
	ancho: number;
	alto: number;
	/** `null` en el chip «+N». */
	pista: Pista | null;
	/** Pistas colapsadas en un chip «+N». */
	ocultas?: Pista[];
}

/** Zona bajo el punto (x, y) del canvas, o `null`. */
export function etiquetaEnPunto(zonas: ZonaEtiqueta[], x: number, y: number): ZonaEtiqueta | null {
	for (const z of zonas) {
		if (x >= z.x && x <= z.x + z.ancho && y >= z.y && y <= z.y + z.alto) return z;
	}
	return null;
}

const ALTO_CHIP = 16;

function rectRedondo(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
	const rr = Math.min(r, w / 2, h / 2);
	ctx.beginPath();
	ctx.moveTo(x + rr, y);
	ctx.arcTo(x + w, y, x + w, y + h, rr);
	ctx.arcTo(x + w, y + h, x, y + h, rr);
	ctx.arcTo(x, y + h, x, y, rr);
	ctx.arcTo(x, y, x + w, y, rr);
	ctx.closePath();
}

/** Columna fija a la izquierda donde van las etiquetas de pista (como en GitKraken). */
export const ANCHO_COLUMNA_ETIQUETAS = 160;

/** Ancho en px de la zona izquierda: columna de etiquetas + carriles del grafo (el texto va a la derecha). */
export function anchoGrafo(filas: Fila[]): number {
	return ANCHO_COLUMNA_ETIQUETAS + (Math.min(maxCarril(filas) + 1, MAX_CARRILES_VISIBLES) * ANCHO_CARRIL) + 12;
}

export const xCarril = (c: number) => ANCHO_COLUMNA_ETIQUETAS + 12 + c * ANCHO_CARRIL;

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
	/** Perfiles de GitLab por `claveAutor(email)`. */
	perfiles?: Record<string, PerfilGitlab>;
	/** Se llama cuando termina de bajar una foto, para repintar. */
	alLlegarFoto?: () => void;
	/** Pistas (ramas) a mostrar como etiquetas junto a su surco. */
	pistas?: Pista[];
	/** Rol de cada una de las primeras columnas. */
	principales?: string[];
	/** Nombre de la pista destino resaltada durante un arrastre (anillo latón). */
	resaltada?: string;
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

export function dibujar(ctx: CanvasRenderingContext2D, o: OpcionesDibujo): ZonaEtiqueta[] {
	const zonas: ZonaEtiqueta[] = [];
	const { surcos, filas, desde, hasta, scrollTop, ancho, alto, dpr } = o;
	roles = o.principales ?? [];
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
		return zonas;
	}

	const total = filas.length;
	const gAncho = anchoGrafo(filas);
	const yTop = (i: number) => i * ALTO_FILA - scrollTop;
	const ahora = o.ahoraMs ?? Date.now();
	const etiquetas = o.pistas && o.pistas.length > 0 ? mapaEtiquetas(o.pistas) : null;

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
		const perfil = s ? o.perfiles?.[claveAutor(s.email)] : undefined;
		const foto = perfil ? imagenDeAvatar(perfil.avatar_url, o.alLlegarFoto ?? (() => {})) : null;
		if (foto) {
			// Foto del autor recortada en círculo, con aro del color del carril.
			const r = sel ? RADIO_FOTO + 1 : RADIO_FOTO;
			ctx.save();
			ctx.beginPath();
			ctx.arc(x, y, r, 0, Math.PI * 2);
			ctx.clip();
			ctx.drawImage(foto, x - r, y - r, r * 2, r * 2);
			ctx.restore();
			ctx.beginPath();
			ctx.arc(x, y, r, 0, Math.PI * 2);
			ctx.lineWidth = 2;
			ctx.strokeStyle = sel ? CREMA : colorCarril(f.carril);
			ctx.stroke();
			continue;
		}
		// Sin foto (aún no llega, no se encontró o no hay GitLab): mismo tamaño, con la inicial.
		const r = sel ? RADIO_FOTO + 1 : RADIO_FOTO;
		ctx.beginPath();
		ctx.arc(x, y, r, 0, Math.PI * 2);
		ctx.fillStyle = sel ? CREMA : colorCarril(f.carril);
		ctx.fill();
		ctx.lineWidth = 2;
		ctx.strokeStyle = CARBON;
		ctx.stroke();
		if (f.conexiones.length > 1) {
			// Surco de mezcla: puntito central.
			ctx.beginPath();
			ctx.arc(x, y, 2.5, 0, Math.PI * 2);
			ctx.fillStyle = CARBON;
			ctx.fill();
		} else {
			const inicial = (perfil?.username || s?.autor || '').trim().charAt(0).toUpperCase();
			if (inicial) {
				ctx.font = `600 12px ${FUENTE_UI}`;
				ctx.textAlign = 'center';
				ctx.textBaseline = 'middle';
				ctx.fillStyle = CARBON;
				ctx.fillText(inicial, x, y + 0.5);
				ctx.textAlign = 'left';
			}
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

		const xResumen = xT;
		const delSurco = etiquetas?.get(s.id);
		if (delSurco) {
			ctx.font = `11px ${FUENTE_MONO}`;
			ctx.textAlign = 'left';
			// Columna izquierda: las etiquetas de este surco, de borde a borde de la columna.
			const rects = disponerEtiquetas((t) => ctx.measureText(t).width, delSurco, 6, ANCHO_COLUMNA_ETIQUETAS - 12);
			const yChip = yTop(i) + (ALTO_FILA - ALTO_CHIP) / 2;
			const color = colorCarril(f.carril);
			// Línea fina desde la última etiqueta hasta el círculo del surco.
			const finChips = rects.length > 0 ? rects[rects.length - 1].x + rects[rects.length - 1].ancho : 6;
			const xCirculo = xCarril(f.carril) - RADIO_FOTO - 2;
			if (xCirculo > finChips + 2) {
				ctx.globalAlpha = 0.5;
				ctx.lineWidth = 1;
				ctx.strokeStyle = color;
				ctx.beginPath();
				ctx.moveTo(finChips + 2, y);
				ctx.lineTo(xCirculo, y);
				ctx.stroke();
				ctx.globalAlpha = 1;
			}
			for (const r of rects) {
				const p = r.pista;
				rectRedondo(ctx, r.x, yChip, r.ancho, ALTO_CHIP, 5);
				if (p?.actual) {
					ctx.fillStyle = LATON;
					ctx.fill();
					ctx.fillStyle = CARBON;
				} else {
					ctx.globalAlpha = !p || p.remota ? 0.7 : 1;
					ctx.lineWidth = 1;
					ctx.strokeStyle = p?.remota || !p ? HUMO : color;
					ctx.stroke();
					ctx.fillStyle = p?.remota || !p ? HUMO : CREMA;
				}
				ctx.fillText(r.texto, r.x + 6, y + 0.5);
				ctx.globalAlpha = 1;
				if (p && o.resaltada === p.nombre) {
					rectRedondo(ctx, r.x - 2, yChip - 2, r.ancho + 4, ALTO_CHIP + 4, 7);
					ctx.lineWidth = 2;
					ctx.strokeStyle = LATON;
					ctx.stroke();
				}
				zonas.push({ fila: i, x: r.x, y: yChip, ancho: r.ancho, alto: ALTO_CHIP, pista: p, ocultas: r.ocultas });
			}
		}

		ctx.font = `13px ${FUENTE_UI}`;
		ctx.fillStyle = CREMA;
		ctx.textAlign = 'left';
		ctx.fillText(recortar(ctx, s.resumen, xAutor - xResumen - 12), xResumen, y);

		if (wAutor > 40) {
			ctx.font = `12px ${FUENTE_MONO}`;
			ctx.fillStyle = HUMO;
			const usuario = o.perfiles?.[claveAutor(s.email)]?.username;
			const quien = usuario ? `@${usuario}` : s.autor || '(sin nombre)';
			ctx.fillText(recortar(ctx, quien, wAutor - 8), xAutor, y);
		}
		ctx.textAlign = 'right';
		ctx.font = `12px ${FUENTE_MONO}`;
		ctx.fillStyle = LATON;
		ctx.fillText(fechaRelativa(s.fecha, ahora), xFecha, y);
		ctx.textAlign = 'left';
	}
	return zonas;
}
