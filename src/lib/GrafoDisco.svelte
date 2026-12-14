<script lang="ts">
	import { onMount } from 'svelte';
	import type { Fila, Surco } from './api';
	import { filasVisibles } from './graph/viewport';
	import { ALTO_FILA, dibujar, filaEnY } from './graph/canvas';

	interface Props {
		surcos: Surco[];
		filas: Fila[];
		seleccionado: string | null;
		/** true mientras hay una tanda pedida y sin llegar: evita repetir `pedirMas`. */
		cargando?: boolean;
		seleccionar: (id: string) => void;
		pedirMas: () => void;
	}
	let { surcos, filas, seleccionado, cargando = false, seleccionar, pedirMas }: Props = $props();

	const UMBRAL_MAS = 30;

	let contenedor: HTMLDivElement;
	let canvas: HTMLCanvasElement;
	let scrollTop = 0;
	let ancho = $state(0);
	let alto = $state(0);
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
		dibujar(ctx, { surcos, filas, desde, hasta, scrollTop, ancho, alto, dpr, seleccionado });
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

	function alClic(e: MouseEvent) {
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
		};
	});

	// Redibuja al cambiar datos o selección.
	$effect(() => {
		void surcos;
		void filas;
		void seleccionado;
		void cargando;
		programar();
	});
</script>

<div class="contenedor" bind:this={contenedor} onscroll={alScroll} role="listbox" tabindex="0" aria-label="Disco">
	<div class="espaciador" style:height="{filas.length * ALTO_FILA}px"></div>
	<!-- svelte-ignore a11y_click_events_have_key_events -->
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<canvas bind:this={canvas} onclick={alClic} style:width="{ancho}px" style:height="{alto}px"></canvas>
</div>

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
	canvas {
		position: sticky;
		top: 0;
		display: block;
		/* El canvas ocupa la vista; el espaciador (absoluto) define el alto de scroll. */
	}
</style>
