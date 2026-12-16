<script lang="ts">
	import { onMount } from 'svelte';
	import {
		abortarMezcla,
		diffMesa,
		estadoMesa,
		estadoMezcla,
		leerConflicto,
		mensajeDeError,
		resolverArchivo,
		resolverConLado,
		terminarMezcla,
		type ArchivoEnConflicto,
		type EstadoMezcla,
		type LadoCompleto
	} from './api';
	import { bloquesSinDecidir, componerArchivo, resultadoDeBloque, type Decision } from './conflictos';

	interface Props {
		/** Lo que se está mezclando (puede no saberse al retomar). */
		pista: string | null;
		/** Pista donde estás. */
		destino?: string | null;
		terminada: (idSurco: string) => void;
		abortada: () => void;
		avisar: (texto: string) => void;
	}
	let { pista, destino = null, terminada, abortada, avisar }: Props = $props();

	/** Líneas de contexto que se muestran alrededor de cada bloque. */
	const CONTEXTO = 3;

	let estado = $state<EstadoMezcla | null>(null);
	let cargando = $state(true);
	let ocupado = $state(false);
	let abortando = $state(false);
	/** Mezcla de «Vista»: nada en conflicto, solo confirmar los cambios. */
	let soloVista = $state(false);
	let cambios = $state<string[]>([]);

	let seleccion = $state<string | null>(null);
	let conflicto = $state<ArchivoEnConflicto | null>(null);
	let cargandoArchivo = $state(false);
	let decisiones = $state<(Decision | undefined)[]>([]);
	let textos = $state<string[]>([]);
	let diff = $state('');
	// Descarta respuestas de selecciones viejas.
	let epoca = 0;

	const sinResolver = $derived(estado?.sin_resolver ?? []);
	const resueltos = $derived(estado?.resueltos ?? []);
	const nBloques = $derived((conflicto?.trozos ?? []).filter((t) => t.tipo === 'conflicto').length);
	const faltan = $derived(conflicto ? bloquesSinDecidir(conflicto.trozos, decisiones).length : 0);
	const puedeTerminar = $derived(estado !== null && estado.sin_resolver.length === 0);

	type Segmento =
		| { tipo: 'ctx'; cabeza: string[]; iguales: number; cola: string[] }
		| { tipo: 'bloque'; n: number; nuestro: string; suyo: string };

	const lineasDe = (t: string) => {
		const l = t.split('\n').map((x) => x.replace(/\r$/, ''));
		if (l[l.length - 1] === '') l.pop();
		return l;
	};

	/** Trozos comunes plegados: solo el contexto pegado a cada bloque. */
	const segmentos = $derived.by(() => {
		const trozos = conflicto?.trozos ?? [];
		const salida: Segmento[] = [];
		let n = 0;
		trozos.forEach((x, i) => {
			if (x.tipo === 'conflicto') {
				salida.push({ tipo: 'bloque', n: n++, nuestro: x.nuestro, suyo: x.suyo });
				return;
			}
			const l = lineasDe(x.texto);
			const hayAntes = i > 0;
			const hayDespues = i < trozos.length - 1;
			const cabeza = hayAntes ? CONTEXTO : 0;
			const cola = hayDespues ? CONTEXTO : 0;
			if (l.length <= cabeza + cola) {
				salida.push({ tipo: 'ctx', cabeza: l, iguales: 0, cola: [] });
			} else {
				salida.push({
					tipo: 'ctx',
					cabeza: l.slice(0, cabeza),
					iguales: l.length - cabeza - cola,
					cola: l.slice(l.length - cola)
				});
			}
		});
		return salida;
	});

	function claseDiff(linea: string): string {
		if (linea.startsWith('+++') || linea.startsWith('---')) return 'cab';
		if (linea.startsWith('@@')) return 'hunk';
		if (linea.startsWith('+')) return 'mas';
		if (linea.startsWith('-')) return 'menos';
		return '';
	}

	/** Lee el estado y deja elegido el primer archivo pendiente (o el primero de la vista previa). */
	async function cargar(primera: boolean) {
		cargando = true;
		try {
			const e = await estadoMezcla();
			if (!e.en_curso) {
				avisar('Ya no hay una mezcla en curso.');
				abortada();
				return;
			}
			estado = e;
			if (primera) soloVista = e.sin_resolver.length === 0 && e.resueltos.length === 0;
			if (soloVista) {
				if (cambios.length === 0) {
					const mesa = await estadoMesa();
					cambios = mesa.filter((c) => c.estado_preparado.trim() !== '').map((c) => c.ruta);
				}
				if (seleccion === null || !cambios.includes(seleccion)) await elegir(cambios[0] ?? null);
			} else if (seleccion === null || !e.sin_resolver.includes(seleccion)) {
				await elegir(e.sin_resolver[0] ?? null);
			}
		} catch (err) {
			avisar(mensajeDeError(err));
		} finally {
			cargando = false;
		}
	}

	async function elegir(ruta: string | null) {
		const mia = ++epoca;
		seleccion = ruta;
		conflicto = null;
		diff = '';
		decisiones = [];
		textos = [];
		if (ruta === null || (!soloVista && resueltos.includes(ruta))) return;
		cargandoArchivo = true;
		try {
			if (soloVista) {
				const d = await diffMesa(ruta, true);
				if (mia === epoca) diff = d;
			} else {
				const c = await leerConflicto(ruta);
				if (mia !== epoca) return;
				conflicto = c;
				const n = c.trozos.filter((t) => t.tipo === 'conflicto').length;
				decisiones = new Array(n).fill(undefined);
				textos = new Array(n).fill('');
			}
		} catch (err) {
			if (mia === epoca) avisar(mensajeDeError(err));
		} finally {
			if (mia === epoca) cargandoArchivo = false;
		}
	}

	function decidir(n: number, bloque: { nuestro: string; suyo: string }, d: 'nuestro' | 'suyo' | 'ambos') {
		decisiones[n] = d;
		textos[n] = resultadoDeBloque({ tipo: 'conflicto', ...bloque, base: null }, d);
	}

	function editar(n: number, valor: string) {
		textos[n] = valor;
		decisiones[n] = { editado: valor };
	}

	/** Ejecuta una acción que cambia la mezcla, sin quedarse nunca trabado. */
	async function accion(f: () => Promise<void>) {
		ocupado = true;
		try {
			await f();
		} catch (err) {
			avisar(mensajeDeError(err));
		} finally {
			ocupado = false;
		}
	}

	const guardar = () =>
		accion(async () => {
			if (!conflicto) return;
			await resolverArchivo(conflicto.ruta, componerArchivo(conflicto.trozos, decisiones));
			seleccion = null;
			await cargar(false);
		});

	const quedarme = (lado: LadoCompleto) =>
		accion(async () => {
			if (!conflicto) return;
			await resolverConLado(conflicto.ruta, lado);
			seleccion = null;
			await cargar(false);
		});

	const terminar = () =>
		accion(async () => {
			terminada(await terminarMezcla());
		});

	const abortar = () =>
		accion(async () => {
			try {
				await abortarMezcla();
				abortada();
			} finally {
				abortando = false;
			}
		});

	onMount(() => {
		void cargar(true);
	});
</script>

<div class="mesa" role="dialog" aria-modal="true" aria-label="Mezcla en curso">
	<header>
		<h2>
			Mezclando <em>{pista ?? estado?.pista ?? 'otra pista'}</em>{#if destino}
				en <em>{destino}</em>{/if}
		</h2>
		<div class="botones">
			{#if abortando}
				<span class="pregunta">¿Abortar y dejar todo como estaba?</span>
				<button class="peligro" disabled={ocupado} onclick={abortar}>Sí, abortar</button>
				<button disabled={ocupado} onclick={() => (abortando = false)}>No</button>
			{:else}
				<button class="peligro" disabled={ocupado} onclick={() => (abortando = true)}>Abortar mezcla</button>
			{/if}
			<button class="ir" disabled={!puedeTerminar || ocupado || cargando} onclick={terminar}>
				{soloVista ? 'Confirmar mezcla' : 'Terminar mezcla'}
			</button>
		</div>
	</header>

	<div class="cuerpo">
		<nav aria-label="Archivos de la mezcla">
			{#if cargando && estado === null}
				<p class="vacio">Leyendo la mezcla…</p>
			{:else if soloVista}
				<h3>Cambiarían ({cambios.length})</h3>
				<ul>
					{#each cambios as r (r)}
						<li>
							<button class:sel={seleccion === r} onclick={() => elegir(r)} title={r}>{r}</button>
						</li>
					{/each}
				</ul>
			{:else}
				<h3>Por resolver ({sinResolver.length})</h3>
				<ul>
					{#each sinResolver as r (r)}
						<li>
							<button class:sel={seleccion === r} onclick={() => elegir(r)} title={r}>{r}</button>
						</li>
					{/each}
				</ul>
				<h3>Resueltos ({resueltos.length})</h3>
				<ul>
					{#each resueltos as r (r)}
						<li>
							<button class="hecho" class:sel={seleccion === r} onclick={() => elegir(r)} title={r}>{r}</button>
						</li>
					{/each}
				</ul>
			{/if}
		</nav>

		<main>
			{#if cargandoArchivo || cargando}
				<p class="vacio">Cargando…</p>
			{:else if soloVista}
				{#if seleccion === null}
					<p class="vacio">No hay cambios que mezclar.</p>
				{:else}
					<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
					<div class="diff" tabindex="0" role="region" aria-label="Diff de {seleccion}">
						{#if diff.trim() === ''}
							<p class="vacio">Sin diff de texto para este archivo.</p>
						{:else}
							{#each diff.split('\n') as linea, i (i)}
								<div class="l {claseDiff(linea)}">{linea || ' '}</div>
							{/each}
						{/if}
					</div>
				{/if}
			{:else if seleccion !== null && resueltos.includes(seleccion)}
				<p class="vacio">«{seleccion}» ya está resuelto.</p>
			{:else if conflicto === null}
				<p class="vacio">
					{puedeTerminar ? 'Todo resuelto: ya puedes terminar la mezcla.' : 'Elige un archivo de la izquierda.'}
				</p>
			{:else if conflicto.binario}
				<div class="binario">
					<h3>{conflicto.ruta}</h3>
					<p>Es un archivo binario o fue borrado en uno de los lados: no se puede mezclar línea a línea.</p>
					<div class="grandes">
						<button disabled={ocupado} onclick={() => quedarme('nuestro')}>Quedarme con el nuestro</button>
						<button disabled={ocupado} onclick={() => quedarme('suyo')}>Quedarme con el suyo</button>
					</div>
				</div>
			{:else}
				<div class="barra">
					<h3>{conflicto.ruta}</h3>
					<span class="chico">
						{faltan === 0 ? 'Todos los bloques decididos' : `Faltan ${faltan} bloque${faltan === 1 ? '' : 's'}`}
					</span>
					<button class="ir" disabled={faltan > 0 || ocupado} onclick={guardar}>Guardar archivo</button>
				</div>
				{#each segmentos as s, i (i)}
					{#if s.tipo === 'ctx'}
						<div class="ctx">
							{#each s.cabeza as l, j (j)}
								<div class="l">{l || ' '}</div>
							{/each}
							{#if s.iguales > 0}
								<div class="plegado">… {s.iguales} líneas iguales</div>
							{/if}
							{#each s.cola as l, j (j)}
								<div class="l">{l || ' '}</div>
							{/each}
						</div>
					{:else}
						<section class="bloque" aria-label="Bloque {s.n + 1}">
							<div class="elige">
								<span class="chico">Bloque {s.n + 1} de {nBloques}</span>
								<button disabled={ocupado} onclick={() => decidir(s.n, s, 'nuestro')}>Nuestro</button>
								<button disabled={ocupado} onclick={() => decidir(s.n, s, 'suyo')}>Suyo</button>
								<button disabled={ocupado} onclick={() => decidir(s.n, s, 'ambos')}>Ambos</button>
							</div>
							<div class="tres">
								<div class="panel">
									<h4>Nuestro{destino ? ` (${destino})` : ''}</h4>
									<pre>{s.nuestro}</pre>
								</div>
								<div class="panel">
									<h4>Suyo{pista ? ` (${pista})` : ''}</h4>
									<pre>{s.suyo}</pre>
								</div>
								<div class="panel" class:listo={decisiones[s.n] !== undefined}>
									<h4>Resultado{typeof decisiones[s.n] === 'object' ? ' (editado)' : ''}</h4>
									<textarea
										aria-label="Resultado del bloque {s.n + 1}"
										placeholder="Elige Nuestro, Suyo o Ambos"
										spellcheck="false"
										value={textos[s.n] ?? ''}
										oninput={(e) => editar(s.n, e.currentTarget.value)}
									></textarea>
								</div>
							</div>
						</section>
					{/if}
				{/each}
			{/if}
		</main>
	</div>
</div>

<style>
	.mesa {
		position: fixed;
		inset: 0;
		z-index: 100;
		display: flex;
		flex-direction: column;
		background: var(--carbon);
		color: var(--crema);
	}
	header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
		padding: 10px 16px;
		background: var(--funda);
		border-bottom: 1px solid var(--laton);
	}
	h2 {
		margin: 0;
		font-family: var(--fuente-titulo);
		font-weight: 600;
		font-size: 22px;
	}
	h2 em {
		color: var(--laton);
		font-style: normal;
	}
	h3 {
		margin: 0 0 6px;
		font-family: var(--fuente-titulo);
		font-size: 16px;
		font-weight: 600;
	}
	h4 {
		margin: 0;
		padding: 4px 8px;
		font-family: var(--fuente-mono);
		font-size: 11px;
		font-weight: 400;
		color: var(--humo);
		border-bottom: 1px solid var(--surco);
	}
	.botones {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}
	.cuerpo {
		flex: 1;
		min-height: 0;
		display: grid;
		grid-template-columns: 260px 1fr;
	}
	nav {
		overflow: auto;
		padding: 12px;
		background: var(--vinilo);
		border-right: 1px solid var(--surco);
	}
	nav ul {
		list-style: none;
		margin: 0 0 14px;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 3px;
	}
	nav li button {
		width: 100%;
		text-align: left;
		font-family: var(--fuente-mono);
		font-size: 11px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	nav li button.hecho {
		color: var(--verde);
	}
	nav li button.sel {
		border-color: var(--laton);
		background: var(--funda);
	}
	main {
		overflow: auto;
		padding: 12px 16px;
		min-width: 0;
	}
	button {
		background: var(--vinilo);
		color: var(--crema);
		border: 1px solid var(--surco);
		border-radius: 6px;
		padding: 5px 11px;
		font-size: 12px;
		cursor: pointer;
	}
	button:hover:not(:disabled) {
		border-color: var(--laton);
	}
	button:focus-visible,
	textarea:focus-visible,
	.diff:focus-visible {
		outline: 2px solid var(--cian);
		outline-offset: 2px;
	}
	button:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}
	.ir {
		border-color: var(--cian);
		color: var(--cian);
	}
	.peligro {
		border-color: var(--burdeos);
		color: var(--burdeos);
	}
	.pregunta {
		font-size: 12px;
	}
	.vacio {
		color: var(--humo);
		font-size: 13px;
	}
	.chico {
		font-family: var(--fuente-mono);
		font-size: 11px;
		color: var(--humo);
	}
	.barra {
		display: flex;
		align-items: center;
		gap: 12px;
		margin-bottom: 10px;
	}
	.barra h3 {
		margin: 0;
		font-family: var(--fuente-mono);
		font-size: 13px;
		flex: 1;
		overflow-wrap: anywhere;
	}
	.ctx,
	pre,
	textarea,
	.diff {
		font-family: var(--fuente-mono);
		font-size: 12px;
		line-height: 1.5;
	}
	.ctx {
		color: var(--humo);
		opacity: 0.7;
		margin: 6px 0;
	}
	.l {
		white-space: pre;
		overflow-x: auto;
	}
	.plegado {
		padding: 2px 0;
		font-style: italic;
		color: var(--laton);
	}
	.bloque {
		margin: 10px 0;
		border: 1px solid var(--surco);
		border-radius: 6px;
		background: var(--vinilo);
	}
	.elige {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 6px 8px;
		border-bottom: 1px solid var(--surco);
	}
	.elige .chico {
		flex: 1;
	}
	.tres {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
	}
	.panel {
		min-width: 0;
		border-right: 1px solid var(--surco);
	}
	.panel:last-child {
		border-right: 0;
	}
	.panel.listo {
		box-shadow: inset 0 0 0 1px var(--verde);
	}
	pre {
		margin: 0;
		padding: 6px 8px;
		overflow: auto;
		min-height: 3em;
	}
	textarea {
		display: block;
		width: 100%;
		min-height: 6em;
		box-sizing: border-box;
		resize: vertical;
		padding: 6px 8px;
		background: transparent;
		color: var(--crema);
		border: 0;
		white-space: pre;
	}
	.binario {
		max-width: 560px;
	}
	.grandes {
		display: flex;
		gap: 12px;
		margin-top: 14px;
	}
	.grandes button {
		flex: 1;
		padding: 18px 12px;
		font-size: 14px;
	}
	.diff {
		overflow: auto;
	}
	.l.cab {
		color: var(--humo);
	}
	.l.hunk {
		color: var(--cian);
	}
	.l.mas {
		color: var(--verde);
	}
	.l.menos {
		color: var(--burdeos);
	}
</style>
