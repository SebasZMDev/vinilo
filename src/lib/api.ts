import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

// Tipos espejo de vinilo-core (nombres de campo tal como los serializa serde).

export interface Surco {
	id: string;
	padres: string[];
	autor: string;
	email: string;
	fecha: number;
	resumen: string;
}

export interface Pista {
	nombre: string;
	punta: string;
	remota: boolean;
	actual: boolean;
}

export interface Conexion {
	desde_carril: number;
	hacia_carril: number;
	/** Índice de fila del padre; `surcos.length` = fuera de la tanda. */
	hacia_fila: number;
}

export interface Fila {
	surco_idx: number;
	carril: number;
	conexiones: Conexion[];
	/** Otros carriles con línea vertical que cruza esta fila. */
	carriles_activos: number[];
}

export interface Filtro {
	autor: string | null;
	pista: string | null;
}

export interface ArchivoCambiado {
	ruta: string;
	/** Un carácter: A, M, D, R... */
	estado: string;
	diff: string;
}

export interface DetalleSurco {
	id: string;
	mensaje: string;
	archivos: ArchivoCambiado[];
}

export interface ResultadoFetch {
	ruta: string;
	ok: boolean;
	mensaje: string;
}

export interface RespuestaSurcos {
	/** Rol de la rama principal de cada una de las primeras columnas. */
	principales: string[];
	surcos: Surco[];
	filas: Fila[];
}

/** true cuando corre dentro de Tauri; si no (p. ej. `npm run dev` en el navegador) se usan datos simulados. */
export const enTauri = () => typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

async function llamar<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
	if (enTauri()) return invoke<T>(cmd, args);
	const { simular } = await import('./simulado');
	return (await simular(cmd, args)) as T;
}

export const abrirRepo = (ruta: string) => llamar<void>('abrir_repo', { ruta });
export const buscarRepos = (ruta: string) => llamar<string[]>('buscar_repos', { ruta });
export const listarPistas = () => llamar<Pista[]>('listar_pistas');
export const listarAutores = () => llamar<string[]>('listar_autores');
/** Devuelve los surcos acumulados 0..desde+tanda con su layout completo (ver commands.rs). */
export const cargarSurcos = (desde: number, filtro: Filtro) =>
	llamar<RespuestaSurcos>('cargar_surcos', { desde, filtro });
export const detalleSurco = (id: string) => llamar<DetalleSurco>('detalle_surco', { id });
export const traerLoNuevo = (rutas: string[]) => llamar<ResultadoFetch[]>('traer_lo_nuevo', { rutas });

/** Diálogo para elegir una carpeta; `null` si se cancela. */
export async function elegirCarpeta(titulo = 'Elige una carpeta con repositorios'): Promise<string | null> {
	if (!enTauri()) return 'C:/Simulado';
	const r = await open({ directory: true, multiple: false, title: titulo });
	return typeof r === 'string' ? r : null;
}

/** Texto legible de cualquier error que llegue de un comando. */
export function mensajeDeError(e: unknown): string {
	if (typeof e === 'string') return e;
	if (e instanceof Error) return e.message;
	return 'Algo salió mal y no hay más detalle.';
}

// --- Mesa de trabajo (v2) ---

export interface CambioArchivo {
	ruta: string;
	/** ' ' si no hay; A, M, D... */
	estado_preparado: string;
	/** ' ' si no hay; M, D o '?' (sin rastrear). */
	estado_sin_preparar: string;
}

export const estadoMesa = () => llamar<CambioArchivo[]>('estado_mesa');
export const prepararArchivos = (archivos: string[]) => llamar<void>('preparar_archivos', { archivos });
export const quitarPreparados = (archivos: string[]) => llamar<void>('quitar_preparados', { archivos });
export const diffMesa = (archivo: string, preparado: boolean) => llamar<string>('diff_mesa', { archivo, preparado });
export const hacerSurco = (mensaje: string) => llamar<string>('hacer_surco', { mensaje });
export type ResultadoMezcla =
	| { estado: 'mezclada' }
	| { estado: 'ya_al_dia' }
	| { estado: 'conflicto'; archivos: string[] }
	| { estado: 'en_curso'; archivos: string[] };

export interface EstadoMezcla {
	en_curso: boolean;
	pista: string | null;
	sin_resolver: string[];
	resueltos: string[];
}

/** Un trozo de archivo en conflicto: texto común o un bloque con ambos lados. */
export type Trozo =
	| { tipo: 'comun'; texto: string }
	| { tipo: 'conflicto'; nuestro: string; suyo: string; base: string | null };

export interface ArchivoEnConflicto {
	ruta: string;
	binario: boolean;
	trozos: Trozo[];
}

export type ModoMezcla = 'rapida' | 'vista' | 'resolver';
export type LadoCompleto = 'nuestro' | 'suyo';

export const iniciarMezcla = (pista: string, modo: ModoMezcla) =>
	llamar<ResultadoMezcla>('iniciar_mezcla', { pista, modo });
export const estadoMezcla = () => llamar<EstadoMezcla>('estado_mezcla');
export const leerConflicto = (archivo: string) => llamar<ArchivoEnConflicto>('leer_conflicto', { archivo });
export const resolverConLado = (archivo: string, lado: LadoCompleto) =>
	llamar<void>('resolver_con_lado', { archivo, lado });
export const resolverArchivo = (archivo: string, texto: string) =>
	llamar<void>('resolver_archivo', { archivo, texto });
/** Devuelve el id corto del surco de mezcla. */
export const terminarMezcla = () => llamar<string>('terminar_mezcla');
export const abortarMezcla = () => llamar<void>('abortar_mezcla');
/** Cambia a `destino` y luego inicia la mezcla de `origen`; no vuelve atrás si la mezcla falla. */
export const cambiarYMezclar = (destino: string, origen: string, modo: ModoMezcla) =>
	llamar<ResultadoMezcla>('cambiar_y_mezclar', { destino, origen, modo });

export const crearPista = (nombre: string, desde: string | null, cambiar: boolean) =>
	llamar<void>('crear_pista', { nombre, desde, cambiar });
export const cambiarPista = (nombre: string) => llamar<void>('cambiar_pista', { nombre });
export const borrarPista = (nombre: string) => llamar<void>('borrar_pista', { nombre });
export const mezclarPista = (pista: string) => llamar<ResultadoMezcla>('mezclar_pista', { pista });

// --- GitLab (vía glab; Vinilo no guarda tokens) ---

export interface ProyectoRemoto {
	ruta: string;
	nombre: string;
	descripcion: string;
	ultima_actividad: string;
	archivado: boolean;
}

export const glabListo = () => llamar<boolean>('glab_listo');
export const listarProyectosGitlab = () => llamar<ProyectoRemoto[]>('listar_proyectos_gitlab');
export interface PerfilGitlab {
	/** El email del surco con el que se buscó. */
	email: string;
	username: string;
	avatar_url: string;
}

/** Usuario y foto de GitLab para autores `[email, nombre]`; los no encontrados no vienen. */
export const perfilesGitlab = (autores: [string, string][]) =>
	llamar<PerfilGitlab[]>('perfiles_gitlab', { autores });
/** Clona `proyecto` dentro de `carpeta`; devuelve la ruta del repo clonado. */
export const clonarProyecto = (proyecto: string, carpeta: string) =>
	llamar<string>('clonar_proyecto', { proyecto, carpeta });
