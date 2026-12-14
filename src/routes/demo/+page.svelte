<script lang="ts">
	// SOLO DESARROLLO: página para ver GrafoDisco sin Tauri, con datos sintéticos.
	// No la enlaza nada de la app; se puede quitar sin afectar a Vinilo.
	import GrafoDisco from '$lib/GrafoDisco.svelte';
	import type { Fila, Surco } from '$lib/api';

	// PRNG determinista (mulberry32).
	function rng(seed: number) {
		return () => {
			seed = (seed + 0x6d2b79f5) | 0;
			let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
			t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
			return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
		};
	}

	/** Réplica simple del layout de vinilo-core (graph.rs) para la demo. */
	function disponer(surcos: Surco[]): Fila[] {
		const fuera = surcos.length;
		const idx = new Map(surcos.map((s, i) => [s.id, i]));
		const carriles: (string | null)[] = [];
		const libre = () => {
			const i = carriles.indexOf(null);
			if (i >= 0) return i;
			carriles.push(null);
			return carriles.length - 1;
		};
		return surcos.map((s, i) => {
			let carril = carriles.indexOf(s.id);
			if (carril < 0) carril = libre();
			const activos = carriles.flatMap((e, c) => (c !== carril && e !== null && e !== s.id ? [c] : []));
			carriles.forEach((e, c) => {
				if (c !== carril && e === s.id) carriles[c] = null;
			});
			carriles[carril] = null;
			const conexiones = s.padres.map((p, n) => {
				let h = carriles.indexOf(p);
				if (h < 0) {
					h = n === 0 ? carril : libre();
					carriles[h] = p;
				}
				return { desde_carril: carril, hacia_carril: h, hacia_fila: idx.get(p) ?? fuera };
			});
			return { surco_idx: i, carril, conexiones, carriles_activos: activos };
		});
	}

	/** Genera historia del más nuevo al más viejo con ramas y mezclas. */
	function generar(n: number): Surco[] {
		const r = rng(42);
		const autores = ['Ana Quispe', 'Luis Ramos', 'Sofía Díaz', 'Mateo 🎸', ''];
		const ahora = Math.floor(Date.now() / 1000);
		// Se construye del viejo al nuevo y se invierte.
		const orden: Surco[] = [];
		const puntas: string[] = []; // puntas de ramas abiertas
		for (let i = 0; i < n; i++) {
			const id = `s${i.toString(16).padStart(6, '0')}`;
			const padres: string[] = [];
			if (puntas.length) {
				const k = Math.floor(r() * puntas.length);
				padres.push(puntas[k]);
				const x = r();
				if (x < 0.1 && puntas.length > 1) {
					// mezcla: segundo padre distinto, cierra esa rama
					const j = (k + 1 + Math.floor(r() * (puntas.length - 1))) % puntas.length;
					padres.push(puntas[j]);
					puntas.splice(j, 1);
					puntas[puntas.indexOf(padres[0])] = id;
				} else if (x < 0.22 && puntas.length < 6) {
					puntas.push(id); // abre rama nueva desde el mismo padre
				} else {
					puntas[k] = id;
				}
			} else {
				puntas.push(id);
			}
			orden.push({
				id,
				padres,
				autor: autores[Math.floor(r() * autores.length)],
				email: 'demo@example.com',
				fecha: ahora - (n - i) * 5400 - Math.floor(r() * 3000),
				resumen: `Surco ${i}: ajuste de ${['grafo', 'filtros', 'detalle', 'tema', 'núcleo'][i % 5]}`
			});
		}
		const nuevos = orden.reverse();
		return nuevos;
	}

	const TOTAL = 5000;
	const TANDA = 500;
	const todos = generar(TOTAL);
	// Al cortar la tanda, los padres que quedan fuera apuntan "fuera de tanda" (hacia_fila = length).
	let cantidad = $state(TANDA);
	let cargando = $state(false);
	let seleccionado = $state<string | null>(null);

	const surcos = $derived(todos.slice(0, cantidad));
	const filas = $derived(disponer(surcos));

	function pedirMas() {
		if (cargando || cantidad >= TOTAL) return;
		cargando = true;
		setTimeout(() => {
			cantidad = Math.min(TOTAL, cantidad + TANDA);
			cargando = false;
		}, 150);
	}
</script>

<main>
	<header>
		<h1>Disco de prueba</h1>
		<span class="meta">{cantidad} / {TOTAL} surcos{seleccionado ? ` · ${seleccionado}` : ''}</span>
	</header>
	<section>
		<GrafoDisco {surcos} {filas} {seleccionado} {cargando} seleccionar={(id) => (seleccionado = id)} {pedirMas} />
	</section>
</main>

<style>
	main {
		height: 100vh;
		display: flex;
		flex-direction: column;
	}
	header {
		display: flex;
		align-items: baseline;
		gap: 16px;
		padding: 12px 20px;
		border-bottom: 1px solid var(--surco);
	}
	h1 {
		margin: 0;
		font-family: var(--fuente-titulo);
		font-weight: 600;
		font-size: 28px;
	}
	.meta {
		font-family: var(--fuente-mono);
		font-size: 12px;
		color: var(--humo);
	}
	section {
		flex: 1;
		min-height: 0;
	}
</style>
