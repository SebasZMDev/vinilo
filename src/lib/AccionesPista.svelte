<script lang="ts">
	import { palabraDeConfirmacion } from './ambientes';
	import { destinosDeCambio } from './pistas';
	import { borrarPista, cambiarPista, crearPista, iniciarMezcla, mensajeDeError, type Pista } from './api';

	interface Props {
		pistas: Pista[];
		deshabilitado?: boolean;
		/** Se llama tras cada acción para refrescar pistas y grafo. */
		cambio: () => void | Promise<void>;
		/** La mezcla quedó en curso: la página abre la mesa de conflictos. */
		mezclaEnCurso: (pista: string) => void;
		/** Mezclar en una rama protegida: la página abre la confirmación. */
		pedirProtegida: (origen: string) => void;
	}
	let { pistas, deshabilitado = false, cambio, mezclaEnCurso, pedirProtegida }: Props = $props();

	type Accion = 'crear' | 'cambiar' | 'borrar' | 'mezclar';
	const BOTONES: [Accion, string][] = [
		['crear', 'Nueva pista'],
		['cambiar', 'Cambiar'],
		['borrar', 'Borrar'],
		['mezclar', 'Mezclar']
	];

	let abierta = $state<Accion | null>(null);
	let nombre = $state('');
	let elegida = $state('');
	let cambiarAlCrear = $state(true);
	let ocupado = $state(false);
	let confirmando = $state(false);
	let mensaje = $state<{ tipo: 'ok' | 'aviso' | 'error'; texto: string } | null>(null);

	const actual = $derived(pistas.find((p) => !p.remota && p.actual)?.nombre ?? null);
	const otras = $derived(pistas.filter((p) => !p.remota && !p.actual));

	function abrir(a: Accion) {
		abierta = abierta === a ? null : a;
		confirmando = false;
		nombre = '';
		elegida = '';
	}

	async function ejecutar(f: () => Promise<{ tipo: 'ok' | 'aviso'; texto: string }>) {
		ocupado = true;
		mensaje = null;
		try {
			mensaje = await f();
			abierta = null;
		} catch (e) {
			mensaje = { tipo: 'error', texto: mensajeDeError(e) };
		} finally {
			ocupado = false;
			confirmando = false;
		}
		await cambio();
	}

	const crear = () =>
		ejecutar(async () => {
			const n = nombre.trim();
			await crearPista(n, null, cambiarAlCrear);
			return { tipo: 'ok', texto: cambiarAlCrear ? `Pista «${n}» creada y activa.` : `Pista «${n}» creada.` };
		});

	const cambiar = () =>
		ejecutar(async () => {
			await cambiarPista(elegida);
			return { tipo: 'ok', texto: `Ahora estás en «${elegida}».` };
		});

	const borrar = () =>
		ejecutar(async () => {
			await borrarPista(elegida);
			return { tipo: 'ok', texto: `Pista «${elegida}» borrada.` };
		});

	const mezclar = () =>
		ejecutar(async () => {
			const r = await iniciarMezcla(elegida, 'resolver');
			if (r.estado === 'en_curso' || r.estado === 'conflicto') {
				mezclaEnCurso(elegida);
				return { tipo: 'aviso', texto: `Mezcla de «${elegida}» en curso: resuélvela en la mesa.` };
			}
			return {
				tipo: 'ok',
				texto:
					r.estado === 'ya_al_dia'
						? `«${actual}» ya tenía todo lo de «${elegida}».`
						: `«${elegida}» mezclada en «${actual}».`
			};
		});
</script>

<div class="acciones">
	<div class="fila">
		{#each BOTONES as [a, t] (a)}
			<button class:on={abierta === a} disabled={deshabilitado || ocupado} onclick={() => abrir(a)}>{t}</button>
		{/each}
	</div>

	{#if abierta !== null || mensaje}
	<div class="flotante">
	{#if abierta !== null}
		<div class="fila">
			{#if abierta === 'crear'}
				<input placeholder="nombre-de-la-pista" bind:value={nombre} />
				<label class="chico"><input type="checkbox" bind:checked={cambiarAlCrear} /> pasarme a ella</label>
				<button class="ir" disabled={ocupado || nombre.trim() === ''} onclick={crear}>Crear</button>
			{:else}
				<select bind:value={elegida} onchange={() => (confirmando = false)}>
					<option value="">Elige una pista…</option>
					{#each abierta === 'cambiar' ? destinosDeCambio(pistas) : otras as p (p.nombre)}
						<option value={p.nombre}>{p.nombre}{p.remota ? ' (del servidor)' : ''}</option>
					{/each}
				</select>
				{#if abierta === 'cambiar'}
					<button class="ir" disabled={ocupado || elegida === ''} onclick={cambiar}>Cambiar</button>
				{:else if confirmando}
					<span class="pregunta">
						{abierta === 'borrar'
							? `¿Borrar «${elegida}»? Solo si ya está mezclada.`
							: `¿Mezclar «${elegida}» en «${actual}»?`}
					</span>
					<button class="ir" disabled={ocupado} onclick={abierta === 'borrar' ? borrar : mezclar}>Sí</button>
					<button disabled={ocupado} onclick={() => (confirmando = false)}>No</button>
				{:else}
					<button class="ir" disabled={elegida === ''} onclick={() => {
						if (abierta === 'mezclar' && actual && palabraDeConfirmacion({ nombre: actual, remota: false })) {
							abierta = null;
							pedirProtegida(elegida);
						} else confirmando = true;
					}}>
						{abierta === 'borrar' ? 'Borrar…' : 'Mezclar…'}
					</button>
				{/if}
			{/if}
		</div>
	{/if}

	{#if mensaje}
		<div class="msg {mensaje.tipo}" role="status">
			<span>{mensaje.texto}</span>
			<button onclick={() => (mensaje = null)} aria-label="Descartar">×</button>
		</div>
	{/if}
	</div>
	{/if}
</div>

<style>
	.acciones {
		position: relative;
	}
	/* Panel flotante bajo los botones: no cambia el alto del encabezado. */
	.flotante {
		position: absolute;
		top: calc(100% + 8px);
		right: 0;
		z-index: 20;
		display: flex;
		flex-direction: column;
		gap: 6px;
		min-width: 320px;
		max-width: min(560px, 90vw);
		padding: 8px 10px;
		background: var(--funda);
		border: 1px solid var(--laton);
		border-radius: 4px;
	}
	.fila {
		display: flex;
		align-items: center;
		gap: 6px;
		flex-wrap: wrap;
	}
	button,
	input:not([type='checkbox']),
	select {
		background: var(--vinilo);
		color: var(--crema);
		border: 1px solid var(--surco);
		border-radius: 6px;
		padding: 4px 9px;
		font-size: 12px;
	}
	button {
		cursor: pointer;
	}
	button:hover:not(:disabled),
	button.on {
		border-color: var(--laton);
	}
	button:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}
	.ir {
		border-color: var(--cian);
		color: var(--cian);
	}
	.chico,
	.pregunta {
		font-family: var(--fuente-mono);
		font-size: 11px;
		color: var(--humo);
	}
	.pregunta {
		color: var(--crema);
	}
	.msg {
		display: flex;
		justify-content: space-between;
		gap: 10px;
		padding: 5px 9px;
		border-radius: 6px;
		font-size: 12px;
		max-width: 520px;
		overflow-wrap: anywhere;
		border: 1px solid var(--surco);
	}
	.msg.ok {
		border-color: var(--cian);
	}
	.msg.aviso {
		border-color: var(--laton);
	}
	.msg.error {
		border-color: var(--burdeos);
		background: rgba(181, 72, 63, 0.18);
	}
	.msg button {
		border: 0;
		background: none;
		padding: 0 2px;
		font-size: 16px;
		line-height: 1;
	}
</style>
