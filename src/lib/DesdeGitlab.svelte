<script lang="ts">
	import { onMount } from 'svelte';
	import {
		clonarProyecto,
		elegirCarpeta,
		glabListo,
		listarProyectosGitlab,
		mensajeDeError,
		type ProyectoRemoto
	} from './api';

	interface Props {
		/** Rutas de los repos recién clonados, para sumarlos a la lista de discos. */
		clonados: (rutas: string[]) => void;
		cerrar: () => void;
	}
	let { clonados, cerrar }: Props = $props();

	type Estado = 'cargando' | 'sin_glab' | 'listo' | 'error';
	let estado = $state<Estado>('cargando');
	let errorLista = $state('');
	let proyectos = $state<ProyectoRemoto[]>([]);
	let busqueda = $state('');
	let elegidos = $state<string[]>([]);
	let verArchivados = $state(false);
	let destino = $state<string | null>(null);
	let clonando = $state(false);
	/** Resultado por proyecto: ruta local si salió bien, o el motivo si falló. */
	let resultado = $state<Record<string, { ok: boolean; texto: string }>>({});

	const pendientes = $derived(elegidos.filter((r) => !resultado[r]?.ok));

	const visibles = $derived(
		proyectos.filter(
			(p) =>
				(verArchivados || !p.archivado) &&
				(busqueda.trim() === '' || `${p.ruta} ${p.descripcion}`.toLowerCase().includes(busqueda.trim().toLowerCase()))
		)
	);

	onMount(async () => {
		try {
			if (!(await glabListo())) {
				estado = 'sin_glab';
				return;
			}
			proyectos = await listarProyectosGitlab();
			estado = 'listo';
		} catch (e) {
			errorLista = mensajeDeError(e);
			estado = 'error';
		}
	});

	function alternar(ruta: string) {
		elegidos = elegidos.includes(ruta) ? elegidos.filter((r) => r !== ruta) : [...elegidos, ruta];
	}

	async function pedirDestino() {
		destino = (await elegirCarpeta('Elige la carpeta donde se clonarán los proyectos')) ?? destino;
	}

	async function clonar() {
		if (clonando || destino === null || pendientes.length === 0) return;
		clonando = true;
		const hechos: string[] = [];
		for (const ruta of elegidos) {
			if (resultado[ruta]?.ok) continue;
			try {
				const local = await clonarProyecto(ruta, destino);
				resultado[ruta] = { ok: true, texto: 'Clonado' };
				hechos.push(local);
			} catch (e) {
				resultado[ruta] = { ok: false, texto: mensajeDeError(e) };
			}
		}
		clonando = false;
		if (hechos.length > 0) clonados(hechos);
	}

	const fecha = (iso: string) => (iso ? iso.slice(0, 10) : '');
</script>

<div class="fondo" role="presentation" onclick={(e) => e.target === e.currentTarget && !clonando && cerrar()}>
	<div class="panel" role="dialog" aria-modal="true" aria-label="Traer desde GitLab">
		<header>
			<h2>Traer desde GitLab</h2>
			<button class="x" onclick={cerrar} disabled={clonando} aria-label="Cerrar">×</button>
		</header>

		{#if estado === 'cargando'}
			<p class="nota">Leyendo tus proyectos…</p>
		{:else if estado === 'sin_glab'}
			<p class="nota">
				No encontré <code>glab</code> con sesión iniciada. Instálalo e inicia sesión con
				<code>glab auth login</code>. Vinilo usa esa sesión y no guarda ningún token.
			</p>
		{:else if estado === 'error'}
			<p class="error">{errorLista}</p>
		{:else}
			<div class="barra">
				<input type="search" placeholder="Buscar proyecto" bind:value={busqueda} aria-label="Buscar proyecto" />
				<label><input type="checkbox" bind:checked={verArchivados} /> Archivados</label>
			</div>

			<ul>
				{#each visibles as p (p.ruta)}
					{@const r = resultado[p.ruta]}
					<li class:archivado={p.archivado}>
						<label>
							<input
								type="checkbox"
								checked={elegidos.includes(p.ruta)}
								disabled={clonando || r?.ok}
								onchange={() => alternar(p.ruta)}
							/>
							<span class="ruta">{p.ruta}</span>
							<span class="fecha">{fecha(p.ultima_actividad)}</span>
						</label>
						{#if p.descripcion}<p class="desc">{p.descripcion}</p>{/if}
						{#if r}<p class={r.ok ? 'hecho' : 'error'}>{r.texto}</p>{/if}
					</li>
				{:else}
					<li class="nota">Ningún proyecto coincide.</li>
				{/each}
			</ul>

			<footer>
				<button onclick={pedirDestino} disabled={clonando}>
					{destino ? 'Cambiar carpeta' : 'Elegir carpeta de destino'}
				</button>
				<span class="destino" title={destino ?? ''}>{destino ?? 'Sin carpeta elegida'}</span>
				<button class="primario" onclick={clonar} disabled={clonando || destino === null || pendientes.length === 0}>
					{clonando ? 'Clonando…' : `Clonar ${pendientes.length}`}
				</button>
			</footer>
		{/if}
	</div>
</div>

<style>
	.fondo {
		position: fixed;
		inset: 0;
		z-index: 30;
		display: grid;
		place-items: center;
		background: rgba(11, 11, 12, 0.72);
	}
	.panel {
		display: flex;
		flex-direction: column;
		gap: 10px;
		width: min(640px, 92vw);
		max-height: 80vh;
		padding: 16px;
		background: var(--funda);
		border: 1px solid var(--laton);
		border-radius: 4px;
	}
	header {
		display: flex;
		justify-content: space-between;
		align-items: center;
	}
	h2 {
		margin: 0;
		font-family: var(--fuente-mono);
		font-size: 11px;
		font-weight: 500;
		letter-spacing: 0.18em;
		text-transform: uppercase;
		color: var(--laton);
	}
	.x {
		background: none;
		border: 0;
		color: var(--humo);
		font-size: 20px;
		line-height: 1;
		cursor: pointer;
	}
	.barra {
		display: flex;
		gap: 12px;
		align-items: center;
		font-size: 13px;
		color: var(--humo);
	}
	input[type='search'] {
		flex: 1;
		background: var(--vinilo);
		color: var(--crema);
		border: 1px solid var(--surco);
		border-radius: 6px;
		padding: 6px 8px;
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		overflow-y: auto;
		min-height: 120px;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	li {
		padding: 5px 6px;
		border-radius: 3px;
	}
	li label {
		display: flex;
		gap: 8px;
		align-items: baseline;
		font-size: 14px;
		color: var(--crema);
		cursor: pointer;
	}
	li.archivado .ruta {
		color: var(--humo);
	}
	.ruta {
		flex: 1;
		overflow-wrap: anywhere;
	}
	.fecha {
		font-family: var(--fuente-mono);
		font-size: 11px;
		color: var(--humo);
	}
	.desc,
	.nota {
		margin: 2px 0 0 24px;
		font-size: 12px;
		color: var(--humo);
	}
	.panel > .nota {
		margin: 0;
	}
	.hecho {
		margin: 2px 0 0 24px;
		font-size: 12px;
		color: var(--verde);
	}
	.error {
		margin: 2px 0 0 24px;
		font-size: 12px;
		color: var(--burdeos);
		overflow-wrap: anywhere;
	}
	.panel > .error {
		margin: 0;
	}
	code {
		font-family: var(--fuente-mono);
		color: var(--crema);
	}
	footer {
		display: flex;
		gap: 10px;
		align-items: center;
		padding-top: 8px;
		border-top: 1px solid var(--surco);
	}
	.destino {
		flex: 1;
		font-family: var(--fuente-mono);
		font-size: 11px;
		color: var(--humo);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	footer button {
		background: var(--vinilo);
		color: var(--crema);
		border: 1px solid var(--surco);
		border-radius: 6px;
		padding: 7px 10px;
		font-size: 13px;
		cursor: pointer;
	}
	footer button.primario {
		border-color: var(--cian);
		color: var(--cian);
	}
	button:disabled {
		opacity: 0.45;
		cursor: default;
	}
	button:focus-visible,
	input:focus-visible {
		outline: 1px solid var(--cian);
	}
</style>
