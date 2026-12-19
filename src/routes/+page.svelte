<script lang="ts">
	import { onMount } from 'svelte';
	import GrafoDisco from '$lib/GrafoDisco.svelte';
	import PanelRepos from '$lib/PanelRepos.svelte';
	import Filtros from '$lib/Filtros.svelte';
	import DetalleSurco from '$lib/DetalleSurco.svelte';
	import MesaConflictos from '$lib/MesaConflictos.svelte';
	import MenuMezcla from '$lib/MenuMezcla.svelte';
	import MesaTrabajo from '$lib/MesaTrabajo.svelte';
	import AccionesPista from '$lib/AccionesPista.svelte';
	import DesdeGitlab from '$lib/DesdeGitlab.svelte';
	import Ayuda from '$lib/Ayuda.svelte';
	import {
		abrirRepo,
		buscarRepos,
		cambiarYMezclar,
		cargarSurcos,
		detalleSurco,
		estadoMezcla,
		elegirCarpeta,
		enTauri,
		listarAutores,
		listarPistas,
		mensajeDeError,
		perfilesGitlab,
		traerLoNuevo,
		type DetalleSurco as Detalle,
		type Fila,
		type ModoMezcla,
		type PerfilGitlab,
		type Pista,
		type ResultadoFetch,
		type Surco
	} from '$lib/api';
	import { agregarRepo, cargarLista, guardarLista, normalizar, quitarRepo } from '$lib/repos';
	import { claveAutor } from '$lib/graph/canvas';


	let repos = $state<string[]>([]);
	let activo = $state<string | null>(null);
	let autores = $state<string[]>([]);
	let pistas = $state<Pista[]>([]);
	let autor = $state<string | null>(null);
	let pista = $state<string | null>(null);

	let surcos = $state<Surco[]>([]);
	let filas = $state<Fila[]>([]);
	let principales = $state<string[]>([]);
	let cargando = $state(false);
	let cargado = $state(false); // ya llegó la primera tanda del repo/filtro actual
	/** Cambia en cada reinicio de lista: reinicia el scroll del grafo. */
	let claveGrafo = $state(0);

	let seleccionado = $state<string | null>(null);
	let detalle = $state<Detalle | null>(null);
	let cargandoDetalle = $state(false);

	let verMesa = $state(false);
	/** Mezcla en curso (pantalla de conflictos); `pista` es lo que se mezcla, si se sabe. */
	let mezcla = $state<{ pista: string | null } | null>(null);
	const destino = $derived(pistas.find((p) => !p.remota && p.actual)?.nombre ?? null);
	let trayendo = $state(false);
	let resultados = $state<Record<string, ResultadoFetch>>({});

	interface Aviso {
		id: number;
		texto: string;
	}
	let avisos = $state<Aviso[]>([]);
	let siguienteAviso = 1;

	// Contadores para descartar respuestas de peticiones viejas.
	let epoca = 0;
	let epocaDetalle = 0;

	// Perfiles de GitLab (foto y usuario) de los autores, por repo. Se piden una sola vez por autor.
	let perfilesPorRepo = $state<Record<string, Record<string, PerfilGitlab>>>({});
	const perfiles = $derived(perfilesPorRepo[activo ?? ''] ?? {});
	const perfilesPedidos = new Set<string>();

	async function pedirPerfiles(repo: string, lista: Surco[]) {
		// De a 40 autores por vuelta, hasta que no quede ninguno sin pedir.
		for (;;) {
			const nuevos = new Map<string, string>();
			for (const s of lista) {
				const k = claveAutor(s.email);
				if (!k || perfilesPedidos.has(`${repo}|${k}`) || nuevos.has(k)) continue;
				nuevos.set(k, s.autor);
				if (nuevos.size >= 40) break;
			}
			if (nuevos.size === 0) return;
			for (const k of nuevos.keys()) perfilesPedidos.add(`${repo}|${k}`);
			try {
				const hallados = await perfilesGitlab([...nuevos].map(([email, nombre]) => [email, nombre]));
				if (hallados.length > 0) {
					const siguiente = { ...(perfilesPorRepo[repo] ?? {}) };
					for (const p of hallados) siguiente[claveAutor(p.email)] = p;
					perfilesPorRepo = { ...perfilesPorRepo, [repo]: siguiente };
				}
			} catch {
				// Sin glab o sin sesión: el grafo sigue con sus iniciales, sin molestar.
				return;
			}
		}
	}

	$effect(() => {
		const repo = activo;
		const lista = surcos;
		if (repo && lista.length > 0) void pedirPerfiles(repo, lista);
	});

	const claveRuta = (r: string) => normalizar(r).toLowerCase();
	const surcoSeleccionado = $derived(surcos.find((s) => s.id === seleccionado) ?? null);

	function avisar(texto: string) {
		avisos = [...avisos.slice(-2), { id: siguienteAviso++, texto }];
	}
	function descartar(id: number) {
		avisos = avisos.filter((a) => a.id !== id);
	}
	const fallo = (contexto: string, e: unknown) => avisar(`${contexto}: ${mensajeDeError(e)}`);

	onMount(() => {
		repos = cargarLista();
	});

	function reiniciarLista() {
		epoca++;
		surcos = [];
		filas = [];
		cargado = false;
		cargando = false;
		seleccionado = null;
		detalle = null;
		cargandoDetalle = false;
		claveGrafo++;
	}

	async function primeraTanda() {
		const mia = epoca;
		cargando = true;
		try {
			const r = await cargarSurcos(0, { autor, pista });
			if (mia !== epoca) return;
			surcos = r.surcos;
			filas = r.filas;
			principales = r.principales;
			cargado = true;
		} catch (e) {
			if (mia === epoca) {
				cargado = true;
				fallo('No pude leer el disco', e);
			}
		} finally {
			if (mia === epoca) cargando = false;
		}
	}

	/** El backend devuelve lo acumulado 0..desde+tanda con un solo layout: se reemplaza, no se concatena. */
	const ESPERAS_REINTENTO = [2000, 4000, 8000];

	async function pedirMas(intento = 0) {
		if (cargando || !cargado || activo === null) return;
		const mia = epoca;
		cargando = true;
		let reintentar = false;
		try {
			const r = await cargarSurcos(surcos.length, { autor, pista });
			if (mia !== epoca) return;
			surcos = r.surcos;
			filas = r.filas;
			principales = r.principales;
		} catch (e) {
			if (mia === epoca) {
				if (intento === 0 || intento >= ESPERAS_REINTENTO.length) fallo('No pude traer más surcos', e);
				reintentar = intento < ESPERAS_REINTENTO.length;
			}
		} finally {
			if (mia === epoca) cargando = false;
		}
		// Si cambió el repo o el filtro (epoca distinta), no se reintenta.
		if (reintentar) {
			setTimeout(() => {
				if (mia === epoca) void pedirMas(intento + 1);
			}, ESPERAS_REINTENTO[intento]);
		}
	}

	async function cargarMetadatos(mia: number) {
		const [a, p] = await Promise.all([listarAutores(), listarPistas()]);
		if (mia !== epoca) return;
		autores = a;
		pistas = p;
	}

	async function elegirRepo(ruta: string) {
		reiniciarLista();
		const mia = epoca;
		autor = null;
		pista = null;
		autores = [];
		pistas = [];
		activo = ruta;
		mezcla = null;
		try {
			await abrirRepo(ruta);
			if (mia !== epoca) return;
			await cargarMetadatos(mia);
			// Una mezcla a medias (por ejemplo tras cerrar la app) se retoma.
			const m = await estadoMezcla();
			if (mia !== epoca) return;
			if (m.en_curso) mezcla = { pista: m.pista };
		} catch (e) {
			if (mia !== epoca) return;
			activo = null;
			cargado = false;
			fallo(`No pude abrir «${ruta}»`, e);
			return;
		}
		await primeraTanda();
	}

	function cambiarFiltro(nuevoAutor: string | null, nuevaPista: string | null) {
		if (activo === null) return;
		autor = nuevoAutor;
		pista = nuevaPista;
		reiniciarLista();
		void primeraTanda();
	}

	async function seleccionar(id: string) {
		seleccionado = id;
		detalle = null;
		cargandoDetalle = true;
		const mia = ++epocaDetalle;
		const miaLista = epoca;
		try {
			const d = await detalleSurco(id);
			if (mia === epocaDetalle && miaLista === epoca) detalle = d;
		} catch (e) {
			if (mia === epocaDetalle) fallo('No pude leer el surco', e);
		} finally {
			if (mia === epocaDetalle) cargandoDetalle = false;
		}
	}

	async function agregar() {
		try {
			const carpeta = await elegirCarpeta();
			if (!carpeta) return;
			const hallados = await buscarRepos(carpeta);
			if (hallados.length === 0) {
				avisar(`No encontré repositorios de Git en «${carpeta}» (busco hasta 2 niveles).`);
				return;
			}
			let lista = repos;
			for (const r of hallados) lista = agregarRepo(lista, r);
			const nuevos = lista.length - repos.length;
			repos = lista;
			guardarLista(repos);
			if (nuevos === 0) avisar('Esos discos ya estaban en la lista.');
			else if (activo === null) void elegirRepo(hallados[0]);
		} catch (e) {
			fallo('No pude agregar la carpeta', e);
		}
	}

	let verGitlab = $state(false);
	let verAyuda = $state(false);

	/** Suma a la lista los repos recién clonados desde GitLab. */
	function sumarClonados(rutas: string[]) {
		let lista = repos;
		for (const r of rutas) lista = agregarRepo(lista, r);
		repos = lista;
		guardarLista(repos);
		if (activo === null && rutas.length > 0) void elegirRepo(rutas[0]);
	}

	function quitar(ruta: string) {
		repos = quitarRepo(repos, ruta); // solo de la lista; el disco duro no se toca
		guardarLista(repos);
		if (activo !== null && claveRuta(activo) === claveRuta(ruta)) {
			reiniciarLista();
			activo = null;
			autores = [];
			pistas = [];
		}
	}

	async function traer() {
		if (trayendo || repos.length === 0) return;
		trayendo = true;
		try {
			const res = await traerLoNuevo(repos);
			const mapa: Record<string, ResultadoFetch> = {};
			for (const r of res) mapa[claveRuta(r.ruta)] = r;
			resultados = mapa;
			const malos = res.filter((r) => !r.ok).length;
			if (malos > 0) avisar(`${malos} de ${res.length} discos no pudieron traer lo nuevo.`);
			if (activo !== null && mapa[claveRuta(activo)]?.ok) {
				// refresca el disco abierto conservando el filtro
				reiniciarLista();
				const mia = epoca;
				try {
					await cargarMetadatos(mia);
				} catch (e) {
					fallo('No pude refrescar las pistas', e);
				}
				await primeraTanda();
			}
		} catch (e) {
			fallo('No pude traer lo nuevo', e);
		} finally {
			trayendo = false;
		}
	}

	/** Tras crear/cambiar/borrar/mezclar: refresca pistas y grafo conservando el filtro. */
	async function refrescarTrasPista() {
		if (activo === null) return;
		reiniciarLista();
		const mia = epoca;
		try {
			await cargarMetadatos(mia);
		} catch (e) {
			fallo('No pude refrescar las pistas', e);
		}
		if (pista !== null && !pistas.some((p) => p.nombre === pista)) pista = null;
		await primeraTanda();
	}

	// Mezcla por arrastre: soltar una etiqueta sobre otra.
	let propuesta = $state<{ origen: Pista; destino: Pista } | null>(null);
	let mezclando = $state(false);

	function soltarPista(origen: Pista, destinoP: Pista) {
		if (mezclando || mezcla) return;
		propuesta = { origen, destino: destinoP };
	}

	async function elegirModo(modo: ModoMezcla) {
		if (!propuesta || mezclando) return;
		const { origen, destino: dest } = propuesta;
		mezclando = true;
		try {
			const r = await cambiarYMezclar(dest.nombre, origen.nombre, modo);
			propuesta = null;
			if (r.estado === 'en_curso' || r.estado === 'conflicto') {
				mezcla = { pista: origen.nombre };
				await refrescarTrasPista();
			} else {
				avisar(
					r.estado === 'ya_al_dia'
						? `«${dest.nombre}» ya tenía todo lo de «${origen.nombre}».`
						: `Mezclado «${origen.nombre}» en «${dest.nombre}».`
				);
				await refrescarTrasPista();
			}
		} catch (e) {
			propuesta = null;
			fallo('No pude mezclar', e);
			await refrescarTrasPista(); // el cambio de pista pudo haber ocurrido
		} finally {
			mezclando = false;
		}
	}

	function mezclaTerminada(id: string) {
		mezcla = null;
		avisar(`Mezcla terminada: surco ${id.slice(0, 7)}.`);
		void refrescarTrasPista();
	}

	function mezclaAbortada() {
		mezcla = null;
		avisar('Mezcla abortada: todo quedó como estaba.');
		void refrescarTrasPista();
	}

	const hayFiltro = $derived(autor !== null || pista !== null);
</script>

<div class="app">
	<header>
		<div class="marca">
			<h1>Vinilo</h1>
			<span class="sub">visor de discos Git</span>
		</div>
		<Filtros
			{autores}
			{pistas}
			{autor}
			{pista}
			deshabilitado={activo === null}
			cambiarAutor={(a) => cambiarFiltro(a, pista)}
			cambiarPista={(p) => cambiarFiltro(autor, p)}
		/>
		<button class="mesa" onclick={() => (verAyuda = true)}>Cómo funciona</button>
		<button class="mesa" disabled={activo === null} onclick={() => (verMesa = !verMesa)}>
			{verMesa ? 'Ver detalle' : 'Mesa de trabajo'}
		</button>
		<AccionesPista {pistas} deshabilitado={activo === null} cambio={refrescarTrasPista}
			mezclaEnCurso={(p) => (mezcla = { pista: p })}
			pedirProtegida={(nombre) => {
				const origen = pistas.find((p) => !p.remota && p.nombre === nombre);
				const actual = pistas.find((p) => !p.remota && p.actual);
				if (origen && actual) propuesta = { origen, destino: actual };
			}}
		/>
	</header>

	{#if mezcla}
		<MesaConflictos pista={mezcla.pista} {destino} terminada={mezclaTerminada} abortada={mezclaAbortada} {avisar} />
	{/if}

	{#if propuesta}
		<MenuMezcla
			origen={propuesta.origen}
			destino={propuesta.destino}
			actual={destino}
			ocupado={mezclando}
			elegir={elegirModo}
			cancelar={() => (propuesta = null)}
		/>
	{/if}

	{#if verGitlab}
		<DesdeGitlab clonados={sumarClonados} cerrar={() => (verGitlab = false)} />
	{/if}

	{#if verAyuda}
		<Ayuda cerrar={() => (verAyuda = false)} />
	{/if}

	{#if avisos.length > 0}
		<div class="avisos" role="alert">
			{#each avisos as a (a.id)}
				<div class="aviso">
					<span>{a.texto}</span>
					<button onclick={() => descartar(a.id)} aria-label="Descartar aviso">×</button>
				</div>
			{/each}
		</div>
	{/if}

	<div class="cuerpo">
		<PanelRepos
			{repos}
			{activo}
			{resultados}
			{trayendo}
			elegir={elegirRepo}
			{agregar}
			{quitar}
			traer={traer}
			desdeGitlab={() => (verGitlab = true)}
		/>

		<main>
			<section class="disco">
				{#if activo === null}
					<div class="centro">
						<p class="titulo">Ningún disco en el plato</p>
						<p>Agrega una carpeta con repositorios y elige uno de la lista.</p>
						<button class="mesa" onclick={() => (verAyuda = true)}>¿Primera vez? Mira cómo funciona</button>
					</div>
				{:else if cargado && surcos.length === 0}
					<div class="centro">
						<p class="titulo">{hayFiltro ? 'Ningún surco coincide' : 'Disco vacío'}</p>
						<p>
							{hayFiltro
								? 'Prueba con otra persona u otra pista.'
								: 'Este repositorio todavía no tiene surcos (commits).'}
						</p>
					</div>
				{:else}
					{#key claveGrafo}
						<GrafoDisco {surcos} {filas} {seleccionado} {cargando} {perfiles} {pistas} {principales} {seleccionar} {soltarPista} pedirMas={() => pedirMas()} />
					{/key}
					{#if !cargado}
						<div class="cargando">Poniendo la aguja…</div>
					{/if}
				{/if}
			</section>
			<section class="detalle">
				{#if verMesa && activo !== null}
					{#key activo}<MesaTrabajo alHacerSurco={refrescarTrasPista} />{/key}
				{:else}
					<DetalleSurco surco={surcoSeleccionado} {detalle} cargando={cargandoDetalle} />
				{/if}
			</section>
		</main>
	</div>

	{#if !enTauri()}
		<footer>Modo simulado: datos de ejemplo (sin Tauri).</footer>
	{/if}
</div>

<style>
	.app {
		height: 100vh;
		display: flex;
		flex-direction: column;
		background: var(--carbon);
		color: var(--crema);
	}
	header {
		display: flex;
		align-items: center;
		gap: 24px;
		padding: 10px 16px;
		border-bottom: 1px solid var(--laton);
		background: var(--vinilo);
	}
	.marca {
		display: flex;
		align-items: baseline;
		gap: 10px;
		margin-right: auto;
	}
	h1 {
		margin: 0;
		font-family: var(--fuente-titulo);
		font-weight: 600;
		font-size: 28px;
		letter-spacing: -0.01em;
	}
	.sub {
		font-family: var(--fuente-mono);
		font-size: 11px;
		letter-spacing: 0.2em;
		text-transform: uppercase;
		color: var(--cian);
	}
	.mesa {
		background: none;
		border: 1px solid var(--laton);
		color: var(--crema);
		border-radius: 6px;
		padding: 5px 10px;
		font-size: 12px;
		cursor: pointer;
	}
	.mesa:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}
	.avisos {
		display: flex;
		flex-direction: column;
		gap: 1px;
	}
	.aviso {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 12px;
		padding: 8px 16px;
		background: rgba(181, 72, 63, 0.18);
		border-bottom: 1px solid var(--burdeos);
		font-size: 13px;
		overflow-wrap: anywhere;
	}
	.aviso button {
		background: none;
		border: 0;
		color: var(--crema);
		font-size: 18px;
		line-height: 1;
		cursor: pointer;
	}
	.cuerpo {
		flex: 1;
		min-height: 0;
		display: grid;
		grid-template-columns: 250px 1fr;
	}
	main {
		display: grid;
		grid-template-rows: minmax(0, 3fr) minmax(0, 2fr);
		min-width: 0;
		min-height: 0;
	}
	.disco {
		position: relative;
		min-height: 0;
		border-bottom: 1px solid var(--surco);
	}
	.detalle {
		min-height: 0;
	}
	.centro {
		height: 100%;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		color: var(--humo);
		font-size: 14px;
	}
	.centro p {
		margin: 4px 0;
	}
	.titulo {
		font-family: var(--fuente-titulo);
		font-size: 28px;
		color: var(--crema);
	}
	.cargando {
		position: absolute;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(11, 11, 12, 0.7);
		font-family: var(--fuente-mono);
		font-size: 12px;
		letter-spacing: 0.14em;
		text-transform: uppercase;
		color: var(--cian);
	}
	footer {
		padding: 3px 16px;
		font-family: var(--fuente-mono);
		font-size: 11px;
		color: var(--humo);
		border-top: 1px solid var(--surco);
	}
</style>
