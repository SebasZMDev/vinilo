<script lang="ts">
	let { cerrar }: { cerrar: () => void } = $props();

	const PESTANAS = ['Configurar', 'Primer uso', 'Palabras'] as const;
	let pestana = $state<(typeof PESTANAS)[number]>('Configurar');
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && cerrar()} />

<div class="fondo" role="presentation" onclick={(e) => e.target === e.currentTarget && cerrar()}>
	<div class="panel" role="dialog" aria-modal="true" aria-label="Cómo funciona">
		<header>
			<h2>Cómo funciona</h2>
			<button class="x" onclick={cerrar} aria-label="Cerrar">×</button>
		</header>

		<nav>
			{#each PESTANAS as p (p)}
				<button class:on={pestana === p} aria-pressed={pestana === p} onclick={() => (pestana = p)}>{p}</button>
			{/each}
		</nav>

		<div class="texto">
			{#if pestana === 'Configurar'}
				<p>
					Vinilo trabaja sobre carpetas que ya tienes en tu PC. No pide cuenta ni guarda contraseñas. Los comandos se
					escriben en una terminal (en Windows: PowerShell).
				</p>
				<ol>
					<li>
						<b>Instala Git.</b> Comprueba con <code>git --version</code>. Si no está:
						<code>winget install Git.Git</code>, y vuelve a abrir Vinilo.
					</li>
					<li>
						<b>Dile a Git quién eres</b> (una sola vez; sin esto no puedes hacer surcos):
						<code>git config --global user.name "Tu Nombre"</code>
						<code>git config --global user.email "tu@correo.com"</code>
					</li>
					<li>
						<b>Ten tus proyectos en una carpeta.</b> Si todavía no los tienes, clónalos con
						<code>git clone &lt;dirección&gt;</code>
					</li>
					<li>
						<b>Solo si usas GitLab (opcional):</b> <code>winget install GLab.GLab</code> y luego
						<code>glab auth login</code>. Con eso funciona «Traer desde GitLab».
					</li>
				</ol>
			{:else if pestana === 'Primer uso'}
				<ol>
					<li>
						<b>Agregar carpeta</b> (abajo a la izquierda). Elige la carpeta donde están tus proyectos; busca hasta 2
						niveles.
					</li>
					<li><b>Clic en un disco</b> para ver su historial. Arriba es lo más nuevo.</li>
					<li><b>Clic en un punto</b> para ver quién lo hizo, qué archivos tocó y qué cambió.</li>
					<li>
						<b>Traer lo nuevo</b> descarga los cambios del servidor. No toca tus archivos ni actualiza tu pista: para
						eso usa <code>git pull</code> en la terminal.
					</li>
					<li>
						<b>Guardar tu trabajo:</b> «Mesa de trabajo» → marca los archivos → escribe qué cambiaste → «Hacer surco».
					</li>
					<li>
						<b>Mezclar:</b> arrastra la etiqueta de una pista sobre otra, o usa «Mezclar». Si hay conflicto, eliges
						bloque por bloque, y «Abortar mezcla» deja todo como estaba.
					</li>
					<li><b>Ordenar:</b> crea un grupo en el panel de discos y arrastra los repos dentro.</li>
				</ol>
				<p>
					Vinilo todavía <b>no sube cambios</b>: para eso usa <code>git push</code> en la terminal. En «Cambiar», las
					marcadas «(del servidor)» se crean en tu PC al elegirlas.
				</p>
			{:else}
				<dl>
					<dt>Disco</dt>
					<dd>Un repositorio (un proyecto con Git).</dd>
					<dt>Pista</dt>
					<dd>Una rama: una línea de trabajo aparte.</dd>
					<dt>Surco</dt>
					<dd>Un commit: una foto guardada de tus cambios.</dd>
					<dt>Mezclar</dt>
					<dd>Merge: traer lo de una pista a otra.</dd>
					<dt>Preparar</dt>
					<dd>Stage: elegir qué archivos entran en el próximo surco.</dd>
					<dt>Colores</dt>
					<dd>
						main = producción (burdeos), release = pre (latón), develop = QA (verde), integration = dev (cian). En main
						y release Vinilo pide confirmación antes de mezclar.
					</dd>
				</dl>
			{/if}
		</div>
	</div>
</div>

<style>
	.fondo {
		position: fixed;
		inset: 0;
		z-index: 20;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(11, 11, 12, 0.75);
	}
	.panel {
		width: min(620px, 92vw);
		height: min(560px, 88vh);
		display: flex;
		flex-direction: column;
		background: var(--vinilo);
		border: 1px solid var(--laton);
		border-radius: 8px;
		padding: 16px 20px;
	}
	header {
		display: flex;
		justify-content: space-between;
		align-items: center;
	}
	h2 {
		margin: 0;
		font-family: var(--fuente-titulo);
		font-size: 22px;
	}
	button {
		background: none;
		border: 0;
		color: var(--crema);
		cursor: pointer;
	}
	.x {
		font-size: 20px;
	}
	nav {
		display: flex;
		gap: 16px;
		margin-top: 8px;
		border-bottom: 1px solid var(--surco);
	}
	nav button {
		padding: 6px 0;
		font-size: 13px;
		border-bottom: 2px solid transparent;
	}
	nav button.on {
		color: var(--cian);
		border-bottom-color: var(--cian);
	}
	.texto {
		overflow-y: auto;
		font-size: 14px;
		line-height: 1.55;
		user-select: text;
	}
	li {
		margin-bottom: 10px;
	}
	code {
		display: inline-block;
		font-family: var(--fuente-mono);
		font-size: 12px;
		background: var(--funda);
		border-radius: 4px;
		padding: 1px 6px;
	}
	dt {
		font-family: var(--fuente-titulo);
		color: var(--cian);
		margin-top: 10px;
	}
	dd {
		margin: 0;
	}
	button:focus-visible {
		outline: 1px solid var(--cian);
	}
</style>
