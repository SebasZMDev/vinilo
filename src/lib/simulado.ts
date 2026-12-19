// SOLO PARA VER LA UI SIN TAURI (npm run dev en el navegador): datos inventados.
// api.ts lo carga únicamente cuando no existe `window.__TAURI_INTERNALS__`.
import type { ArchivoEnConflicto, DetalleSurco, EstadoMezcla, Fila, Filtro, Pista, RespuestaSurcos, ResultadoFetch, Surco } from './api';

// PRNG determinista (mulberry32).
function rng(seed: number) {
	return () => {
		seed = (seed + 0x6d2b79f5) | 0;
		let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
		t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
		return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
	};
}

/** Réplica simple del layout de vinilo-core (graph.rs) para la demo. */
export function disponer(surcos: Surco[]): Fila[] {
	const fuera = surcos.length;
	const idx = new Map(surcos.map((s, i) => [s.id, i]));
	const carriles: (string | null)[] = [];
	const libre = () => {
		const i = carriles.indexOf(null);
		if (i >= 0) return i;
		carriles.push(null);
		return carriles.length - 1;
	};
	return surcos.map((s, i) => {
		let carril = carriles.indexOf(s.id);
		if (carril < 0) carril = libre();
		const activos = carriles.flatMap((e, c) => (c !== carril && e !== null && e !== s.id ? [c] : []));
		carriles.forEach((e, c) => {
			if (c !== carril && e === s.id) carriles[c] = null;
		});
		carriles[carril] = null;
		const conexiones = s.padres.map((p, n) => {
			let h = carriles.indexOf(p);
			if (h < 0) {
				h = n === 0 ? carril : libre();
				carriles[h] = p;
			}
			return { desde_carril: carril, hacia_carril: h, hacia_fila: idx.get(p) ?? fuera };
		});
		return { surco_idx: i, carril, conexiones, carriles_activos: activos };
	});
}

/** Genera historia del más nuevo al más viejo con ramas y mezclas. */
export function generar(n: number): Surco[] {
	const r = rng(42);
	const autores = ['Ana Quispe', 'Luis Ramos', 'Sofía Díaz', 'Mateo 🎸', ''];
	const ahora = Math.floor(Date.now() / 1000);
	// Se construye del viejo al nuevo y se invierte.
	const orden: Surco[] = [];
	const puntas: string[] = []; // puntas de ramas abiertas
	for (let i = 0; i < n; i++) {
		const id = `s${i.toString(16).padStart(6, '0')}`;
		const padres: string[] = [];
		if (puntas.length) {
			const k = Math.floor(r() * puntas.length);
			padres.push(puntas[k]);
			const x = r();
			if (x < 0.1 && puntas.length > 1) {
				// mezcla: segundo padre distinto, cierra esa rama
				const j = (k + 1 + Math.floor(r() * (puntas.length - 1))) % puntas.length;
				padres.push(puntas[j]);
				puntas.splice(j, 1);
				puntas[puntas.indexOf(padres[0])] = id;
			} else if (x < 0.22 && puntas.length < 6) {
				puntas.push(id); // abre rama nueva desde el mismo padre
			} else {
				puntas[k] = id;
			}
		} else {
			puntas.push(id);
		}
		orden.push({
			id,
			padres,
			autor: autores[Math.floor(r() * autores.length)],
			email: 'demo@example.com',
			fecha: ahora - (n - i) * 5400 - Math.floor(r() * 3000),
			resumen: `Surco ${i}: ajuste de ${['grafo', 'filtros', 'detalle', 'tema', 'núcleo'][i % 5]}`
		});
	}
	const nuevos = orden.reverse();
	return nuevos;
}

const TANDA = 500;
const REPOS: Record<string, { surcos: Surco[] }> = {
	'C:/Simulado/jazz': { surcos: generar(1800) },
	'C:/Simulado/chico': { surcos: generar(40) },
	'C:/Simulado/vacio': { surcos: [] }
};
let actual = '';

const norm = (r: string) => r.replace(/\\/g, '/').replace(/\/+$/, '');
const nombreVisible = (a: string) => (a.trim() === '' ? 'Desconocido' : a);
const espera = (ms = 120) => new Promise((r) => setTimeout(r, ms));

// Mesa simulada (v2).
let mesa: { ruta: string; p: boolean; s: string }[] = [
	{ ruta: 'src/lib/grafo.ts', p: false, s: 'M' },
	{ ruta: 'notas de año.txt', p: false, s: '?' },
	{ ruta: 'README.md', p: true, s: 'M' }
];

// Mezcla simulada: una sola en curso a la vez.
const ARCHIVOS_CONFLICTO = ['src/lib/grafo.ts', 'README.md'];
let mezcla: { pista: string; sin: string[]; resueltos: string[] } | null = null;

export async function simular(cmd: string, args: Record<string, unknown> = {}): Promise<unknown> {
	await espera();
	switch (cmd) {
		case 'abrir_repo': {
			const r = norm(args.ruta as string);
			if (!REPOS[r]) throw new Error(`«${r}» no es un repositorio de Git.`);
			actual = r;
			return null;
		}
		case 'buscar_repos':
			return ['C:/Simulado/jazz', 'C:/Simulado/chico', 'C:/Simulado/vacio'];
		case 'listar_autores':
			return [...new Set(REPOS[actual].surcos.map((s) => nombreVisible(s.autor)))].sort();
		case 'listar_pistas':
			return REPOS[actual].surcos.length === 0
				? []
				: ([
						{ nombre: 'main', punta: REPOS[actual].surcos[0].id, remota: false, actual: true },
						{ nombre: 'feature/grafo', punta: REPOS[actual].surcos[3]?.id ?? '', remota: false, actual: false },
						{ nombre: 'origin/main', punta: REPOS[actual].surcos[0].id, remota: true, actual: false }
					] satisfies Pista[]);
		case 'cargar_surcos': {
			const desde = args.desde as number;
			const f = args.filtro as Filtro;
			let todos = REPOS[actual].surcos;
			if (f.autor) todos = todos.filter((s) => nombreVisible(s.autor) === f.autor);
			const surcos = todos.slice(0, desde + TANDA);
			return { surcos, filas: disponer(surcos), principales: [] } satisfies RespuestaSurcos;
		}
		case 'detalle_surco': {
			const id = args.id as string;
			return {
				id,
				mensaje: 'Ajuste de grafo\n\nCuerpo del mensaje de ejemplo (simulado).',
				archivos: [
					{ ruta: 'src/lib/grafo.ts', estado: 'M', diff: '@@ -1,3 +1,4 @@\n import a from "a";\n-const x = 1;\n+const x = 2;\n+const y = 3;\n' },
					{ ruta: 'README.md', estado: 'A', diff: '@@ -0,0 +1,2 @@\n+# Simulado\n+Texto largo '.concat('para probar el scroll '.repeat(30), '\n') },
					{ ruta: 'viejo.txt', estado: 'D', diff: '@@ -1 +0,0 @@\n-adiós\n' }
				]
			} satisfies DetalleSurco;
		}
		case 'traer_lo_nuevo':
			return (args.rutas as string[]).map((ruta, i) => ({
				ruta,
				ok: i % 2 === 0,
				mensaje: i % 2 === 0 ? 'Al día' : 'Este repositorio no tiene remoto configurado.'
			})) satisfies ResultadoFetch[];
		case 'estado_mesa':
			return mesa.map((m) => ({
				ruta: m.ruta,
				estado_preparado: m.p ? (m.s === '?' ? 'A' : m.s) : ' ',
				estado_sin_preparar: m.p ? ' ' : m.s
			}));
		case 'preparar_archivos':
			for (const m of mesa) if ((args.archivos as string[]).includes(m.ruta)) m.p = true;
			return null;
		case 'quitar_preparados':
			for (const m of mesa) if ((args.archivos as string[]).includes(m.ruta)) m.p = false;
			return null;
		case 'diff_mesa':
			return '@@ -1,2 +1,2 @@\n línea igual\n-vieja\n+nueva\n';
		case 'hacer_surco': {
			if (!(args.mensaje as string).trim()) throw new Error('Escribe un mensaje para el surco.');
			if (!mesa.some((m) => m.p)) throw new Error('No hay nada preparado: prepara al menos un archivo antes de hacer el surco.');
			mesa = mesa.filter((m) => !m.p);
			return 'abcdef0123456789abcdef0123456789abcdef01';
		}
		case 'crear_pista':
		case 'cambiar_pista':
		case 'borrar_pista':
			return null;
		case 'mezclar_pista': {
			const p = args.pista as string;
			if (p.includes('conflicto')) return { estado: 'conflicto', archivos: ['src/lib/grafo.ts', 'README.md'] };
			if (p.includes('al-dia')) return { estado: 'ya_al_dia' };
			return { estado: 'mezclada' };
		}
		case 'iniciar_mezcla':
		case 'cambiar_y_mezclar': {
			const p = (cmd === 'iniciar_mezcla' ? args.pista : args.origen) as string;
			const modo = args.modo as string;
			if (!['rapida', 'vista', 'resolver'].includes(modo)) throw new Error(`Modo de mezcla no válido: «${modo}»`);
			if (mezcla) throw new Error('Ya hay una mezcla en curso: termínala o abórtala primero');
			if (p.includes('al-dia')) return { estado: 'ya_al_dia' };
			if (p.includes('conflicto')) {
				if (modo === 'rapida') return { estado: 'conflicto', archivos: ARCHIVOS_CONFLICTO };
				mezcla = { pista: p, sin: [...ARCHIVOS_CONFLICTO], resueltos: [] };
				return { estado: 'en_curso', archivos: [...ARCHIVOS_CONFLICTO] };
			}
			if (modo === 'vista') {
				mezcla = { pista: p, sin: [], resueltos: [] };
				return { estado: 'en_curso', archivos: [] };
			}
			return { estado: 'mezclada' };
		}
		case 'estado_mezcla':
			return {
				en_curso: !!mezcla,
				pista: mezcla?.pista ?? null,
				sin_resolver: mezcla ? [...mezcla.sin] : [],
				resueltos: mezcla ? [...mezcla.resueltos] : []
			} satisfies EstadoMezcla;
		case 'leer_conflicto': {
			const archivo = args.archivo as string;
			if (!mezcla || !ARCHIVOS_CONFLICTO.includes(archivo)) throw new Error(`«${archivo}» no está en conflicto.`);
			return {
				ruta: archivo,
				binario: false,
				trozos: [
					{ tipo: 'comun', texto: 'línea de arriba\n' },
					{ tipo: 'conflicto', nuestro: 'const x = 1;\n', suyo: 'const x = 2;\n', base: 'const x = 0;\n' },
					{ tipo: 'comun', texto: 'línea del medio\n' },
					{ tipo: 'conflicto', nuestro: 'titulo = "A"\n', suyo: 'titulo = "B"\n', base: null },
					{ tipo: 'comun', texto: 'línea de abajo\n' }
				]
			} satisfies ArchivoEnConflicto;
		}
		case 'resolver_con_lado':
		case 'resolver_archivo': {
			const archivo = args.archivo as string;
			if (cmd === 'resolver_con_lado' && !['nuestro', 'suyo'].includes(args.lado as string))
				throw new Error(`Lado no válido: «${args.lado}»`);
			if (!mezcla || !mezcla.sin.includes(archivo)) throw new Error(`«${archivo}» no está en conflicto.`);
			mezcla.sin = mezcla.sin.filter((f) => f !== archivo);
			mezcla.resueltos.push(archivo);
			return null;
		}
		case 'terminar_mezcla': {
			if (!mezcla) throw new Error('No hay ninguna mezcla en curso que terminar');
			if (mezcla.sin.length) throw new Error(`Aún hay archivos sin resolver: ${mezcla.sin.join(', ')}`);
			mezcla = null;
			return 'abc1234';
		}
		case 'abortar_mezcla':
			if (!mezcla) throw new Error('No hay ninguna mezcla en curso que abortar');
			mezcla = null;
			return null;
		case 'glab_listo':
			return true;
		case 'perfiles_gitlab':
			return ((args?.autores as [string, string][]) ?? []).map(([email, nombre]) => ({
				email,
				username: nombre.toLowerCase().replace(/[^a-z0-9]+/g, '.').replace(/^\.|\.$/g, '') || 'anon',
				avatar_url: ''
			}));
		case 'listar_proyectos_gitlab':
			return [
				{ ruta: 'equipo/alfa', nombre: 'Alfa', descripcion: 'Servicio de ejemplo', ultima_actividad: '2026-12-12T08:30:00Z', archivado: false },
				{ ruta: 'equipo/beta', nombre: 'Beta', descripcion: '', ultima_actividad: '2026-12-10T10:00:00Z', archivado: false },
				{ ruta: 'equipo/viejo', nombre: 'Viejo', descripcion: 'Archivado', ultima_actividad: '2025-01-02T10:00:00Z', archivado: true }
			];
		case 'clonar_proyecto': {
			const proyecto = args.proyecto as string;
			if (proyecto.includes('viejo')) throw new Error('Ya existe una carpeta «viejo» en el destino; no se toca.');
			return `${args.carpeta as string}/${proyecto.split('/').pop()}`;
		}
		default:
			throw new Error(`Comando simulado desconocido: ${cmd}`);
	}
}
