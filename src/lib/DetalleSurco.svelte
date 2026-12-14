<script lang="ts">
	import type { DetalleSurco, Surco } from './api';

	interface Props {
		surco: Surco | null;
		detalle: DetalleSurco | null;
		cargando: boolean;
	}
	let { surco, detalle, cargando }: Props = $props();

	let abierto = $state<string | null>(null);
	// Al cambiar de surco, se abre el primer archivo.
	$effect(() => {
		abierto = detalle?.archivos[0]?.ruta ?? null;
	});

	const ESTADOS: Record<string, string> = { A: 'agregado', M: 'modificado', D: 'borrado', R: 'renombrado' };

	function clase(linea: string): string {
		if (linea.startsWith('+++') || linea.startsWith('---')) return 'cab';
		if (linea.startsWith('@@')) return 'hunk';
		if (linea.startsWith('+')) return 'mas';
		if (linea.startsWith('-')) return 'menos';
		return '';
	}

	const fecha = (t: number) => new Date(t * 1000).toLocaleString('es-PE', { dateStyle: 'medium', timeStyle: 'short' });
	const autor = (a: string) => (a.trim() === '' ? 'Desconocido' : a);
</script>

<section>
	{#if !surco}
		<p class="vacio">Elige un surco del disco para ver su detalle.</p>
	{:else}
		<header>
			<span class="id" title={surco.id}>{surco.id.slice(0, 7)}</span>
			<span class="meta">{autor(surco.autor)} · {fecha(surco.fecha)}</span>
		</header>
		{#if cargando}
			<p class="vacio">Cargando surco…</p>
		{:else if detalle}
			<pre class="mensaje">{detalle.mensaje}</pre>
			{#if detalle.archivos.length === 0}
				<p class="vacio">Este surco no cambia archivos.</p>
			{:else}
				<div class="cuerpo">
					<ul class="archivos">
						{#each detalle.archivos as a (a.ruta)}
							<li>
								<button class:sel={abierto === a.ruta} onclick={() => (abierto = a.ruta)} title={a.ruta}>
									<span class="est e{a.estado}" title={ESTADOS[a.estado] ?? a.estado}>{a.estado}</span>
									<span class="ruta">{a.ruta}</span>
								</button>
							</li>
						{/each}
					</ul>
					<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
					<div class="diff" tabindex="0" role="region" aria-label="Diff del archivo">
						{#each detalle.archivos.filter((a) => a.ruta === abierto) as a (a.ruta)}
							{#if a.diff.trim() === ''}
								<p class="vacio">Sin diff de texto para este archivo.</p>
							{:else}
								{#each a.diff.split('\n') as linea, i (i)}
									<div class="l {clase(linea)}">{linea || ' '}</div>
								{/each}
							{/if}
						{/each}
					</div>
				</div>
			{/if}
		{/if}
	{/if}
</section>

<style>
	section {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px 16px;
		background: var(--vinilo);
		min-height: 0;
		height: 100%;
		box-sizing: border-box;
	}
	header {
		display: flex;
		align-items: baseline;
		gap: 12px;
	}
	.id {
		font-family: var(--fuente-mono);
		color: var(--laton);
		font-size: 13px;
	}
	.meta {
		font-size: 13px;
		color: var(--humo);
	}
	.mensaje {
		margin: 0;
		font-family: var(--fuente-titulo);
		font-size: 18px;
		white-space: pre-wrap;
		max-height: 5.5em;
		overflow-y: auto;
		color: var(--crema);
	}
	.vacio {
		margin: 0;
		font-size: 13px;
		color: var(--humo);
	}
	.cuerpo {
		display: grid;
		grid-template-columns: minmax(160px, 260px) 1fr;
		gap: 10px;
		flex: 1;
		min-height: 0;
	}
	.archivos {
		list-style: none;
		margin: 0;
		padding: 0;
		overflow-y: auto;
		border-right: 1px solid var(--surco);
	}
	.archivos button {
		display: flex;
		gap: 8px;
		align-items: baseline;
		width: 100%;
		background: none;
		border: 0;
		color: var(--crema);
		padding: 4px 8px 4px 0;
		text-align: left;
		cursor: pointer;
		font-size: 13px;
	}
	.archivos button.sel {
		background: var(--funda);
	}
	.ruta {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.est {
		font-family: var(--fuente-mono);
		font-size: 12px;
		min-width: 1.4em;
		text-align: center;
		color: var(--humo);
	}
	.eA {
		color: var(--verde);
	}
	.eM {
		color: var(--laton);
	}
	.eD {
		color: var(--burdeos);
	}
	.diff {
		overflow: auto;
		min-height: 0;
		background: var(--carbon);
		border: 1px solid var(--surco);
		border-radius: 3px;
		font-family: var(--fuente-mono);
		font-size: 12px;
	}
	.l {
		white-space: pre;
		padding: 0 8px;
		min-width: max-content;
	}
	.mas {
		color: var(--verde);
		background: rgba(94, 156, 118, 0.1);
	}
	.menos {
		color: var(--burdeos);
		background: rgba(181, 72, 63, 0.1);
	}
	.hunk {
		color: var(--cian);
	}
	.cab {
		color: var(--humo);
	}
</style>
