<script lang="ts">
	import type { Pista } from './api';

	interface Props {
		autores: string[];
		pistas: Pista[];
		autor: string | null;
		pista: string | null;
		deshabilitado?: boolean;
		cambiarAutor: (autor: string | null) => void;
		cambiarPista: (pista: string | null) => void;
	}
	let { autores, pistas, autor, pista, deshabilitado = false, cambiarAutor, cambiarPista }: Props = $props();

	const nombreVisible = (a: string) => (a.trim() === '' ? 'Desconocido' : a);
	const vacioANulo = (v: string) => (v === '' ? null : v);
</script>

<div class="filtros">
	<label>
		<span>Persona</span>
		<select
			value={autor ?? ''}
			disabled={deshabilitado}
			onchange={(e) => cambiarAutor(vacioANulo(e.currentTarget.value))}
		>
			<option value="">Todas</option>
			{#each autores as a (a)}
				<option value={nombreVisible(a)}>{nombreVisible(a)}</option>
			{/each}
		</select>
	</label>
	<label>
		<span>Pista</span>
		<select
			value={pista ?? ''}
			disabled={deshabilitado}
			onchange={(e) => cambiarPista(vacioANulo(e.currentTarget.value))}
		>
			<option value="">Todas las pistas</option>
			{#each pistas as p (p.nombre)}
				<option value={p.nombre}>{p.nombre}{p.remota ? ' (remota)' : ''}{p.actual ? ' ●' : ''}</option>
			{/each}
		</select>
	</label>
</div>

<style>
	.filtros {
		display: flex;
		gap: 12px;
	}
	label {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	span {
		font-family: var(--fuente-mono);
		font-size: 11px;
		letter-spacing: 0.14em;
		text-transform: uppercase;
		color: var(--humo);
	}
	select {
		background: var(--funda);
		color: var(--crema);
		border: 1px solid var(--surco);
		border-radius: 6px;
		padding: 5px 8px;
		font-family: var(--fuente-ui);
		font-size: 13px;
		max-width: 220px;
	}
	select:focus-visible {
		outline: 1px solid var(--cian);
	}
	select:disabled {
		opacity: 0.5;
	}
</style>
