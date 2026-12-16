<script lang="ts">
	import { onMount } from 'svelte';
	import {
		diffMesa,
		estadoMesa,
		hacerSurco,
		mensajeDeError,
		prepararArchivos,
		quitarPreparados,
		type CambioArchivo
	} from './api';

	interface Props {
		/** Se llama tras hacer un surco, para que la página refresque el grafo. */
		alHacerSurco: (id: string) => void;
	}
	let { alHacerSurco }: Props = $props();

	let cambios = $state<CambioArchivo[]>([]);
	let cargando = $state(false);
	let ocupado = $state(false);
	let error = $state<string | null>(null);
	let hecho = $state<string | null>(null);
	let mensaje = $state('');
	let abierto = $state<{ ruta: string; preparado: boolean } | null>(null);
	let diff = $state('');
	let epocaDiff = 0;

	const preparados = $derived(cambios.filter((c) => c.estado_preparado !== ' '));
	const sinPreparar = $derived(cambios.filter((c) => c.estado_sin_preparar !== ' '));

	const ESTADOS: Record<string, string> = {
		A: 'agregado',
		M: 'modificado',
		D: 'borrado',
		R: 'renombrado',
		'?': 'nuevo, sin rastrear'
	};

	async function refrescar() {
		cargando = true;
		try {
			cambios = await estadoMesa();
			error = null;
			if (abierto && !cambios.some((c) => c.ruta === abierto!.ruta)) abierto = null;
		} catch (e) {
			error = mensajeDeError(e);
		} finally {
			cargando = false;
		}
	}

	async function accion(f: () => Promise<unknown>) {
		if (ocupado) return;
		ocupado = true;
		try {
			await f();
			error = null;
		} catch (e) {
			error = mensajeDeError(e);
		}
		ocupado = false;
		await refrescar();
		if (abierto) void verDiff(abierto.ruta, abierto.preparado);
	}

	const preparar = (rutas: string[]) => accion(() => prepararArchivos(rutas));
	const quitar = (rutas: string[]) => accion(() => quitarPreparados(rutas));

	async function verDiff(ruta: string, preparado: boolean) {
		abierto = { ruta, preparado };
		const mia = ++epocaDiff;
		try {
			const d = await diffMesa(ruta, preparado);
			if (mia === epocaDiff) diff = d;
		} catch (e) {
			if (mia === epocaDiff) {
				diff = '';
				error = mensajeDeError(e);
			}
		}
	}

	async function hacer() {
		if (ocupado) return;
		ocupado = true;
		try {
			const id = await hacerSurco(mensaje);
			hecho = `Surco ${id.slice(0, 7)} hecho.`;
			mensaje = '';
			abierto = null;
			diff = '';
			error = null;
			alHacerSurco(id);
		} catch (e) {
			hecho = null;
			error = mensajeDeError(e);
		}
		ocupado = false;
		await refrescar();
	}

	function clase(linea: string): string {
		if (linea.startsWith('+++') || linea.startsWith('---')) return 'cab';
		if (linea.startsWith('@@')) return 'hunk';
		if (linea.startsWith('+')) return 'mas';
		if (linea.startsWith('-')) return 'menos';
		return '';
	}

	onMount(() => {
		void refrescar();
	});
</script>

<section class="mesa">
	<div class="listas">
		<div class="grupo">
			<h2>
				Preparados ({preparados.length})
				<button disabled={ocupado || preparados.length === 0} onclick={() => quitar(preparados.map((c) => c.ruta))}>
					Quitar todos
				</button>
			</h2>
			<ul>
				{#each preparados as c (c.ruta)}
					<li class:sel={abierto?.ruta === c.ruta && abierto.preparado}>
						<input
							type="checkbox"
							checked
							disabled={ocupado}
							aria-label={`Quitar ${c.ruta} de los preparados`}
							onchange={() => quitar([c.ruta])}
						/>
						<button class="ruta" title={c.ruta} onclick={() => verDiff(c.ruta, true)}>
							<span class="est e{c.estado_preparado}" title={ESTADOS[c.estado_preparado] ?? ''}>{c.estado_preparado}</span>
							{c.ruta}
						</button>
					</li>
				{:else}
					<li class="vacio">Nada preparado todavía.</li>
				{/each}
			</ul>
		</div>
		<div class="grupo">
			<h2>
				Sin preparar ({sinPreparar.length})
				<button disabled={ocupado || sinPreparar.length === 0} onclick={() => preparar(sinPreparar.map((c) => c.ruta))}>
					Preparar todos
				</button>
			</h2>
			<ul>
				{#each sinPreparar as c (c.ruta)}
					<li class:sel={abierto?.ruta === c.ruta && !abierto.preparado}>
						<input
							type="checkbox"
							disabled={ocupado}
							aria-label={`Preparar ${c.ruta}`}
							onchange={() => preparar([c.ruta])}
						/>
						<button class="ruta" title={c.ruta} onclick={() => verDiff(c.ruta, false)}>
							<span class="est e{c.estado_sin_preparar}" title={ESTADOS[c.estado_sin_preparar] ?? ''}>{c.estado_sin_preparar}</span>
							{c.ruta}
						</button>
					</li>
				{:else}
					<li class="vacio">{cargando ? 'Leyendo la mesa…' : 'Mesa limpia: no hay cambios.'}</li>
				{/each}
			</ul>
		</div>
	</div>

	<div class="derecha">
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<div class="diff" tabindex="0" role="region" aria-label="Diff del archivo">
			{#if !abierto}
				<p class="vacio">Elige un archivo para ver su diff.</p>
			{:else if diff.trim() === ''}
				<p class="vacio">Sin diff de texto para este archivo.</p>
			{:else}
				{#each diff.split('\n') as linea, i (i)}
					<div class="l {clase(linea)}">{linea || ' '}</div>
				{/each}
			{/if}
		</div>
		<form
			class="surco"
			onsubmit={(e) => {
				e.preventDefault();
				void hacer();
			}}
		>
			{#if error}
				<p class="error" role="alert">{error}</p>
			{:else if hecho}
				<p class="hecho" role="status">{hecho}</p>
			{/if}
			<textarea
				rows="3"
				placeholder="Mensaje del surco (qué cambia y por qué)"
				bind:value={mensaje}
				oninput={() => (hecho = null)}
				disabled={ocupado}
			></textarea>
			<button class="hacer" type="submit" disabled={ocupado || preparados.length === 0 || mensaje.trim() === ''}>
				Hacer surco
			</button>
		</form>
	</div>
</section>

<style>
	.mesa {
		height: 100%;
		min-height: 0;
		display: grid;
		grid-template-columns: minmax(220px, 2fr) 3fr;
		background: var(--vinilo);
	}
	.listas {
		min-height: 0;
		overflow: auto;
		border-right: 1px solid var(--surco);
	}
	h2 {
		margin: 0;
		padding: 8px 12px;
		display: flex;
		justify-content: space-between;
		align-items: center;
		font-family: var(--fuente-mono);
		font-size: 11px;
		font-weight: 400;
		letter-spacing: 0.14em;
		text-transform: uppercase;
		color: var(--cian);
		border-bottom: 1px solid var(--surco);
	}
	h2 button {
		background: none;
		border: 1px solid var(--surco);
		color: var(--crema);
		border-radius: 5px;
		padding: 2px 8px;
		font-size: 11px;
		cursor: pointer;
	}
	button:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	li {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 2px 12px;
		font-size: 13px;
	}
	li.sel {
		background: var(--funda);
	}
	li.vacio,
	p.vacio {
		color: var(--humo);
		padding: 8px 12px;
		margin: 0;
	}
	.ruta {
		flex: 1;
		min-width: 0;
		text-align: left;
		background: none;
		border: 0;
		color: var(--crema);
		padding: 4px 0;
		cursor: pointer;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.est {
		display: inline-block;
		width: 1.2em;
		font-family: var(--fuente-mono);
		color: var(--humo);
	}
	.eA,
	.e\? {
		color: var(--verde);
	}
	.eM {
		color: var(--laton);
	}
	.eD {
		color: var(--burdeos);
	}
	.derecha {
		min-width: 0;
		min-height: 0;
		display: grid;
		grid-template-rows: minmax(0, 1fr) auto;
	}
	.diff {
		overflow: auto;
		font-family: var(--fuente-mono);
		font-size: 12px;
	}
	.l {
		white-space: pre;
		padding: 0 12px;
	}
	.l.cab {
		color: var(--humo);
	}
	.l.hunk {
		color: var(--cian);
	}
	.l.mas {
		background: rgba(94, 156, 118, 0.16);
		color: var(--verde);
	}
	.l.menos {
		background: rgba(181, 72, 63, 0.16);
		color: var(--burdeos);
	}
	.surco {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 10px 12px;
		border-top: 1px solid var(--surco);
	}
	textarea {
		resize: vertical;
		background: var(--carbon);
		color: var(--crema);
		border: 1px solid var(--surco);
		border-radius: 6px;
		padding: 8px;
		font-family: var(--fuente-ui);
		font-size: 13px;
	}
	.hacer {
		align-self: flex-end;
		background: var(--laton);
		color: var(--carbon);
		border: 0;
		border-radius: 6px;
		padding: 6px 16px;
		font-weight: 600;
		cursor: pointer;
	}
	.error {
		margin: 0;
		padding: 6px 8px;
		background: rgba(181, 72, 63, 0.18);
		border: 1px solid var(--burdeos);
		border-radius: 6px;
		font-size: 13px;
		overflow-wrap: anywhere;
	}
	.hecho {
		margin: 0;
		font-size: 12px;
		color: var(--verde);
	}
</style>
