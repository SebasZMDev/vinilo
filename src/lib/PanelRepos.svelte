<script lang="ts">
	import type { ResultadoFetch } from './api';
	import { agrupar, borrarGrupo, cargarGrupos, crearGrupo, guardarGrupos, moverRepo, plegar, type Grupos } from './grupos';

	interface Props {
		repos: string[];
		activo: string | null;
		/** Resultado del último "traer lo nuevo", por ruta normalizada (minúsculas). */
		resultados: Record<string, ResultadoFetch>;
		trayendo: boolean;
		elegir: (ruta: string) => void;
		agregar: () => void;
		quitar: (ruta: string) => void;
		traer: () => void;
		desdeGitlab: () => void;
	}
	let { repos, activo, resultados, trayendo, elegir, agregar, quitar, traer, desdeGitlab }: Props = $props();

	const nombre = (ruta: string) => ruta.replace(/[\\/]+$/, '').split(/[\\/]/).pop() || ruta;
	const clave = (ruta: string) => ruta.replace(/\\/g, '/').replace(/\/+$/, '').toLowerCase();
	const mismo = (a: string | null, b: string) => a !== null && clave(a) === clave(b);

	let estado = $state(cargarGrupos());
	let nuevo = $state('');
	let arrastrado = $state<string | null>(null);
	/** Grupo bajo el arrastre ('' = sin grupo). */
	let sobre = $state<string | null>(null);
	const secciones = $derived(agrupar(repos, estado));

	function cambiar(e: Grupos) {
		estado = e;
		guardarGrupos(e);
	}

	function crear(e: SubmitEvent) {
		e.preventDefault();
		cambiar(crearGrupo(estado, nuevo));
		nuevo = '';
	}

	function soltar(e: DragEvent, grupo: string | null) {
		e.preventDefault();
		if (arrastrado) cambiar(moverRepo(estado, arrastrado, grupo));
		arrastrado = sobre = null;
	}
</script>

<aside>
	<h2>Discos <span class="cuenta">({repos.length})</span></h2>

	{#if repos.length === 0}
		<p class="vacio">Aún no hay discos. Agrega una carpeta con repositorios.</p>
	{:else}
		<form onsubmit={crear}>
			<input bind:value={nuevo} placeholder="Nuevo grupo…" aria-label="Nombre del nuevo grupo" />
			<button disabled={nuevo.trim() === ''}>Crear</button>
		</form>
		{#each secciones as s (s.nombre ?? '')}
		<section
			class:sobre={sobre === (s.nombre ?? '')}
			aria-label={s.nombre ?? 'Sin grupo'}
			ondragover={(e) => {
				e.preventDefault();
				sobre = s.nombre ?? '';
			}}
			ondrop={(e) => soltar(e, s.nombre)}
		>
			{#if s.nombre !== null}
				<header>
					<button class="titulo" aria-expanded={!s.plegado} onclick={() => cambiar(plegar(estado, s.nombre!))}>
						{s.plegado ? '▸' : '▾'} {s.nombre} <span class="cuenta">({s.repos.length})</span>
					</button>
					<button
						class="quitar"
						title="Borrar el grupo (los repos quedan sin grupo)"
						aria-label="Borrar el grupo {s.nombre}"
						onclick={() => cambiar(borrarGrupo(estado, s.nombre!))}>×</button
					>
				</header>
			{:else if estado.grupos.length > 0}
				<header><span class="titulo">Sin grupo</span></header>
			{/if}
		<ul>
			{#each s.plegado ? [] : s.repos as ruta (ruta)}
				{@const res = resultados[clave(ruta)]}
				<li
					class:activo={mismo(activo, ruta)}
					draggable="true"
					ondragstart={(e) => {
						arrastrado = ruta;
						e.dataTransfer?.setData('text/plain', ruta);
					}}
					ondragend={() => (arrastrado = sobre = null)}
				>
					<button class="repo" onclick={() => elegir(ruta)} title={ruta}>
						<span class="nombre">{nombre(ruta)}</span>
						{#if res}
							<span class="estado" class:ok={res.ok} class:mal={!res.ok}>
								{res.ok ? '✓ descargado' : '✗ falló'}
							</span>
						{/if}
					</button>
					<button
						class="quitar"
						onclick={() => quitar(ruta)}
						title="Quitar de la lista (no borra nada del disco)"
						aria-label="Quitar {nombre(ruta)} de la lista">×</button
					>
					{#if res && !res.ok}
						<p class="error">{res.mensaje}</p>
					{/if}
				</li>
			{/each}
		</ul>
		</section>
		{/each}
	{/if}

	<div class="acciones">
		<button class="primario" onclick={agregar}>Agregar carpeta</button>
		<button onclick={traer} disabled={trayendo || repos.length === 0}>
			{trayendo ? 'Trayendo…' : 'Traer lo nuevo'}
		</button>
		<button onclick={desdeGitlab}>Traer desde GitLab</button>
	</div>
</aside>

<style>
	aside {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 14px;
		background: var(--vinilo);
		border-right: 1px solid var(--surco);
		overflow-y: auto;
		min-height: 0;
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
	.cuenta {
		color: var(--humo);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	li {
		display: grid;
		grid-template-columns: 1fr auto;
		align-items: center;
		border-radius: 3px;
		border-left: 2px solid transparent;
	}
	li.activo {
		background: var(--funda);
		border-left-color: var(--cian);
	}
	.repo {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 2px;
		background: none;
		border: 0;
		padding: 7px 8px;
		color: var(--crema);
		text-align: left;
		cursor: pointer;
		min-width: 0;
	}
	.nombre {
		font-size: 14px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		max-width: 100%;
	}
	.estado {
		font-family: var(--fuente-mono);
		font-size: 11px;
	}
	.ok {
		color: var(--verde);
	}
	.mal {
		color: var(--burdeos);
	}
	.error {
		grid-column: 1 / -1;
		margin: 0 8px 6px;
		font-size: 12px;
		color: var(--burdeos);
		overflow-wrap: anywhere;
	}
	.quitar {
		background: none;
		border: 0;
		color: var(--humo);
		font-size: 18px;
		line-height: 1;
		padding: 4px 8px;
		cursor: pointer;
		border-radius: 3px;
	}
	.quitar:hover {
		color: var(--burdeos);
	}
	form {
		display: flex;
		gap: 6px;
	}
	input {
		flex: 1;
		min-width: 0;
		background: var(--funda);
		color: var(--crema);
		border: 1px solid var(--surco);
		border-radius: 6px;
		padding: 5px 8px;
		font-size: 13px;
	}
	form button {
		background: var(--funda);
		color: var(--crema);
		border: 1px solid var(--surco);
		border-radius: 6px;
		padding: 5px 8px;
		font-size: 12px;
		cursor: pointer;
	}
	section {
		border: 1px dashed transparent;
		border-radius: 3px;
	}
	section.sobre {
		border-color: var(--cian);
	}
	header {
		display: flex;
		justify-content: space-between;
		align-items: center;
	}
	.titulo {
		background: none;
		border: 0;
		padding: 4px 0;
		color: var(--crema);
		font-family: var(--fuente-titulo);
		font-size: 16px;
		text-align: left;
		cursor: pointer;
		overflow-wrap: anywhere;
	}
	.vacio {
		margin: 0;
		font-size: 13px;
		color: var(--humo);
	}
	.acciones {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin-top: auto;
		padding-top: 8px;
	}
	.acciones button {
		background: var(--funda);
		color: var(--crema);
		border: 1px solid var(--surco);
		border-radius: 6px;
		padding: 7px 10px;
		font-size: 13px;
		cursor: pointer;
	}
	.acciones button.primario {
		border-color: var(--cian);
		color: var(--cian);
	}
	.acciones button:disabled {
		opacity: 0.45;
		cursor: default;
	}
	button:focus-visible {
		outline: 1px solid var(--cian);
	}
</style>
