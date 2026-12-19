<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { esperaDeMezcla, palabraDeConfirmacion } from './ambientes';
	import type { ModoMezcla, Pista } from './api';

	interface Props {
		origen: Pista;
		destino: Pista;
		/** Nombre de la pista donde estás ahora. */
		actual: string | null;
		ocupado?: boolean;
		elegir: (modo: ModoMezcla) => void;
		cancelar: () => void;
	}
	let { origen, destino, actual, ocupado = false, elegir, cancelar }: Props = $props();

	let caja: HTMLDivElement;

	/** Segundos de espera antes de poder aceptar (seguridad contra clics sin querer). */
	let restante = $state(untrack(() => esperaDeMezcla(destino)));
	const esperando = $derived(restante > 0);
	const palabra = $derived(palabraDeConfirmacion(destino));
	let escrito = $state('');
	const bloqueado = $derived(esperando || (palabra !== null && escrito.trim() !== palabra));

	function botones(): HTMLElement[] {
		return caja ? [...caja.querySelectorAll<HTMLElement>('input, button:not(:disabled)')] : [];
	}

	function alTecla(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			e.preventDefault();
			if (!ocupado) cancelar();
			return;
		}
		if (e.key !== 'Tab') return;
		const b = botones();
		if (b.length === 0) return;
		const primero = b[0];
		const ultimo = b[b.length - 1];
		if (e.shiftKey && document.activeElement === primero) {
			e.preventDefault();
			ultimo.focus();
		} else if (!e.shiftKey && document.activeElement === ultimo) {
			e.preventDefault();
			primero.focus();
		}
	}

	onMount(() => {
		const previo = document.activeElement as HTMLElement | null;
		botones()[0]?.focus(); // mientras corre la espera, el único activo es «Cancelar»
		const reloj = setInterval(() => {
			restante = Math.max(0, restante - 1);
			if (restante === 0) clearInterval(reloj);
		}, 1000);
		return () => {
			clearInterval(reloj);
			previo?.focus?.();
		};
	});
</script>

<svelte:window onkeydown={alTecla} />

<div class="velo" role="presentation" onclick={() => !ocupado && cancelar()}>
	<div
		class="caja"
		bind:this={caja}
		role="dialog"
		aria-modal="true"
		aria-labelledby="mm-titulo"
		tabindex="-1"
		onclick={(e) => e.stopPropagation()}
		onkeydown={() => {}}
	>
		<h2 id="mm-titulo">Mezclar «{origen.nombre}» en «{destino.nombre}»</h2>
		{#if destino.nombre !== actual}
			<p>Vinilo cambiará a «{destino.nombre}» y traerá lo de «{origen.nombre}».</p>
		{:else}
			<p>Vinilo traerá lo de «{origen.nombre}» a la pista donde estás.</p>
		{/if}
		{#if palabra}
			<label>
				Es una rama protegida. Escribe «{palabra}» para continuar:
				<input bind:value={escrito} disabled={ocupado} autocomplete="off" spellcheck="false" />
			</label>
		{/if}
		{#if ocupado}
			<p class="ocupado" role="status">Mezclando…</p>
		{:else if esperando}
			<p class="ocupado" role="status">Revisa bien: podrás aceptar en {restante} s…</p>
		{/if}
		<div class="botones">
			<button class="principal" disabled={ocupado || bloqueado} onclick={() => elegir('vista')}>
				Ver los cambios primero{esperando ? ` (${restante})` : ''}
			</button>
			<button disabled={ocupado || bloqueado} onclick={() => elegir('resolver')}>
				Mezclar directo{esperando ? ` (${restante})` : ''}
			</button>
			<button disabled={ocupado} onclick={cancelar}>Cancelar</button>
		</div>
	</div>
</div>

<style>
	.velo {
		position: fixed;
		inset: 0;
		z-index: 50;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(11, 11, 12, 0.7);
	}
	.caja {
		min-width: 340px;
		max-width: min(520px, 90vw);
		padding: 18px 20px;
		background: var(--funda);
		border: 1px solid var(--laton);
		border-radius: 6px;
		color: var(--crema);
	}
	h2 {
		margin: 0 0 8px;
		font-family: var(--fuente-titulo);
		font-weight: 600;
		font-size: 22px;
		overflow-wrap: anywhere;
	}
	p {
		margin: 4px 0;
		font-size: 13px;
		color: var(--humo);
		overflow-wrap: anywhere;
	}
	.ocupado {
		font-family: var(--fuente-mono);
		color: var(--cian);
	}
	label {
		display: block;
		margin-top: 10px;
		font-size: 13px;
	}
	input {
		display: block;
		width: 100%;
		box-sizing: border-box;
		margin-top: 4px;
		padding: 6px 8px;
		background: var(--vinilo);
		color: var(--crema);
		border: 1px solid var(--surco);
		border-radius: 6px;
		font-family: var(--fuente-mono);
	}
	.botones {
		display: flex;
		gap: 8px;
		flex-wrap: wrap;
		margin-top: 14px;
	}
	button {
		background: var(--vinilo);
		color: var(--crema);
		border: 1px solid var(--surco);
		border-radius: 6px;
		padding: 6px 12px;
		font-size: 12px;
		cursor: pointer;
	}
	button:hover:not(:disabled),
	button:focus-visible {
		border-color: var(--laton);
	}
	button.principal {
		border-color: var(--cian);
		color: var(--cian);
	}
	button:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}
</style>
