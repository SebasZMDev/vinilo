<script lang="ts">
	import { onMount } from 'svelte';
	import type { Fila, PerfilGitlab, Pista, Surco } from './api';
	import { filasVisibles } from './graph/viewport';
	import { ALTO_FILA, dibujar, etiquetaEnPunto, filaEnY, type ZonaEtiqueta } from './graph/canvas';
	import {
		REPOSO,
		destinoValido,
		mover,
		presionar,
		puedeArrastrar,
		soltar,
		velocidadAutoscroll,
		type EstadoArrastre
	} from './graph/arrastre';

	interface Props {
		surcos: Surco[];
		filas: Fila[];
		seleccionado: string | null;
		/** true mientras hay una tanda pedida y sin llegar: evita repetir `pedirMas`. */
		cargando?: boolean;
		/** Perfiles de GitLab por `claveAutor(email)`; vacío si no hay o aún no llegan. */
		perfiles?: Record<string, PerfilGitlab>;
		/** Pistas a mostrar como etiquetas junto a su surco. */
		pistas?: Pista[];
		/** Rol de cada una de las primeras columnas. */
		principales?: string[];
		seleccionar: (id: string) => void;
		pedirMas: () => void;
		/** Se soltó la etiqueta `origen` sobre la etiqueta `destino`. */
		soltarPista?: (origen: Pista, destino: Pista) => void;
	}
	let { surcos, filas, seleccionado, cargando = false, perfiles = {}, pistas = [], principales = [], seleccionar, pedirMas, soltarPista }: Props = $props();

	const UMBRAL_MAS = 30;

	let contenedor: HTMLDivElement;
	let canvas: HTMLCanvasElement;
	let scrollTop = 0;
	let ancho = $state(0);
	let alto = $state(0);
	let zonas: ZonaEtiqueta[] = [];
	let pendiente = 0;
	let ultimoTotalPedido = -1;

	function programar() {
		if (pendiente) return;
		pendiente = requestAnimationFrame(() => {
			pendiente = 0;
			pintar();
		});
	}

	function pintar() {
		if (!canvas || ancho <= 0 || alto <= 0) return;
		const dpr = window.devicePixelRatio || 1;
		const w = Math.round(ancho * dpr);
		const h = Math.round(alto * dpr);
		if (canvas.width !== w || canvas.height !== h) {
			canvas.width = w;
			canvas.height = h;
		}
		const ctx = canvas.getContext('2d');
		if (!ctx) return;
		const { desde, hasta } = filasVisibles(scrollTop, alto, ALTO_FILA, filas.length);
		zonas = dibujar(ctx, { surcos, filas, desde, hasta, scrollTop, ancho, alto, dpr, seleccionado, perfiles, pistas, principales, alLlegarFoto: programar, resaltada });
		revisarFinal();
	}

	function revisarFinal() {
		const total = filas.length;
		if (total < ultimoTotalPedido) ultimoTotalPedido = -1; // lista reemplazada (p. ej. otro filtro)
		if (cargando || total === 0 || total === ultimoTotalPedido) return;
		const { hasta } = filasVisibles(scrollTop, alto, ALTO_FILA, total, 0);
		if (total - hasta <= UMBRAL_MAS) {
			ultimoTotalPedido = total;
			pedirMas();
		}
	}

	function alScroll() {
		scrollTop = contenedor.scrollTop;
		programar();
	}

	// --- Arrastre de etiquetas (mezclar soltando una pista sobre otra) ---
	let arr: EstadoArrastre = REPOSO;
	let resaltada = $state<string | undefined>(undefined);
	let fantasma = $state<{ x: number; y: number; nombre: string } | null>(null);
	let sobreInvalido = $state(false);
	let clientY = 0;
	let clientX = 0;
	let suprimirClic = false;
	let autoscroll = 0;

	const enCanvas = (e: { clientX: number; clientY: number }) => {
		const r = canvas.getBoundingClientRect();
		return { x: e.clientX - r.left, y: e.clientY - r.top };
	};

	function pistaBajo(): Pista | null {
		const r = canvas.getBoundingClientRect();
		return etiquetaEnPunto(zonas, clientX - r.left, clientY - r.top)?.pista ?? null;
	}

	function refrescarObjetivo() {
		if (arr.fase !== 'arrastrando') return;
		const z = etiquetaEnPunto(zonas, enCanvas({ clientX, clientY }).x, enCanvas({ clientX, clientY }).y);
		const ok = !!z?.pista && destinoValido(arr.origen, z.pista);
		resaltada = ok ? z!.pista!.nombre : undefined;
		// Inválido: sobre una etiqueta que no sirve (remota, «+N» o ella misma).
		sobreInvalido = !!z && !ok;
	}

	function terminarArrastre() {
		arr = REPOSO;
		fantasma = null;
		resaltada = undefined;
		sobreInvalido = false;
		autoscroll = 0;
	}

	function bucleScroll() {
		if (arr.fase !== 'arrastrando') return;
		const r = contenedor.getBoundingClientRect();
		const v = velocidadAutoscroll(clientY - r.top, r.height);
		if (v !== 0) {
			contenedor.scrollTop += v;
			scrollTop = contenedor.scrollTop;
			programar();
			refrescarObjetivo();
		}
		autoscroll = requestAnimationFrame(bucleScroll);
	}

	function alPresionar(e: PointerEvent) {
		if (e.button !== 0 || !soltarPista) return;
		const { x, y } = enCanvas(e);
		const z = etiquetaEnPunto(zonas, x, y);
		const ini = presionar(z?.pista, e.clientX, e.clientY);
		if (ini.fase !== 'posible') return;
		arr = ini;
		clientX = e.clientX;
		clientY = e.clientY;
		canvas.setPointerCapture(e.pointerId);
	}

	function alMover(e: PointerEvent) {
		clientX = e.clientX;
		clientY = e.clientY;
		if (arr.fase === 'ninguno' || arr.fase === 'cancelado' || arr.fase === 'soltado') {
			// Sin arrastre: cursor de mano sobre chips arrastrables.
			if (soltarPista && canvas) {
				const p = etiquetaEnPunto(zonas, enCanvas(e).x, enCanvas(e).y)?.pista;
				canvas.style.cursor = puedeArrastrar(p) ? 'grab' : '';
			}
			return;
		}
		const antes = arr.fase;
		arr = mover(arr, e.clientX, e.clientY);
		if (arr.fase === 'arrastrando') {
			fantasma = { x: e.clientX, y: e.clientY, nombre: arr.origen.nombre };
			if (antes === 'posible') autoscroll = requestAnimationFrame(bucleScroll);
			refrescarObjetivo();
		}
	}

	function alSoltarPuntero(e: PointerEvent) {
		if (arr.fase === 'ninguno') return;
		clientX = e.clientX;
		clientY = e.clientY;
		const habiaArrastre = arr.fase === 'arrastrando';
		const fin = soltar(arr, pistaBajo());
		if (canvas.hasPointerCapture(e.pointerId)) canvas.releasePointerCapture(e.pointerId);
		terminarArrastre();
		if (habiaArrastre) {
			suprimirClic = true;
			setTimeout(() => (suprimirClic = false), 0);
		}
		if (fin.fase === 'soltado') soltarPista?.(fin.origen, fin.destino);
	}

	function alCancelarPuntero() {
		if (arr.fase === 'arrastrando') {
			suprimirClic = true;
			setTimeout(() => (suprimirClic = false), 0);
		}
		terminarArrastre();
	}

	function alTecla(e: KeyboardEvent) {
		if (e.key === 'Escape' && (arr.fase === 'posible' || arr.fase === 'arrastrando')) {
			e.preventDefault();
			alCancelarPuntero();
		}
	}

	function alClic(e: MouseEvent) {
		if (suprimirClic) {
			suprimirClic = false;
			return;
		}
		const r = canvas.getBoundingClientRect();
		const i = filaEnY(e.clientY - r.top, scrollTop, filas.length);
		if (i < 0) return;
		const s = surcos[filas[i].surco_idx];
		if (s) seleccionar(s.id);
	}

	onMount(() => {
		const ro = new ResizeObserver(() => {
			ancho = contenedor.clientWidth;
			alto = contenedor.clientHeight;
			programar();
		});
		ro.observe(contenedor);
		ancho = contenedor.clientWidth;
		alto = contenedor.clientHeight;
		programar();
		return () => {
			ro.disconnect();
			if (pendiente) cancelAnimationFrame(pendiente);
			if (autoscroll) cancelAnimationFrame(autoscroll);
		};
	});

	// Redibuja al cambiar datos o selección.
	$effect(() => {
		void surcos;
		void filas;
		void seleccionado;
		void cargando;
		void perfiles;
		void pistas;
		void resaltada;
		programar();
	});
</script>

<svelte:window onkeydown={alTecla} />

<div class="contenedor" bind:this={contenedor} onscroll={alScroll} role="listbox" tabindex="0" aria-label="Disco">
	<div class="espaciador" style:height="{filas.length * ALTO_FILA}px"></div>
	<!-- svelte-ignore a11y_click_events_have_key_events -->
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<canvas
		bind:this={canvas}
		onclick={alClic}
		onpointerdown={alPresionar}
		onpointermove={alMover}
		onpointerup={alSoltarPuntero}
		onpointercancel={alCancelarPuntero}
		style:width="{ancho}px"
		style:height="{alto}px"
		style:cursor={fantasma ? (sobreInvalido ? 'not-allowed' : resaltada ? 'copy' : 'grabbing') : undefined}
	></canvas>
</div>

{#if fantasma}
	<div class="fantasma" style:left="{fantasma.x + 12}px" style:top="{fantasma.y + 8}px" aria-hidden="true">
		{fantasma.nombre}
	</div>
{/if}

<style>
	.contenedor {
		position: relative;
		overflow-y: auto;
		overflow-x: hidden;
		width: 100%;
		height: 100%;
		background: var(--carbon);
	}
	.espaciador {
		position: absolute;
		top: 0;
		left: 0;
		width: 1px;
		pointer-events: none;
	}
	.fantasma {
		position: fixed;
		z-index: 60;
		pointer-events: none;
		padding: 1px 8px;
		border: 1px solid var(--laton);
		border-radius: 5px;
		background: var(--funda);
		color: var(--crema);
		font-family: var(--fuente-mono);
		font-size: 11px;
		opacity: 0.9;
	}
	canvas {
		touch-action: none;
		position: sticky;
		top: 0;
		display: block;
		/* El canvas ocupa la vista; el espaciador (absoluto) define el alto de scroll. */
	}
</style>
