import { invoke } from '@tauri-apps/api/core';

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
	surcos: Surco[];
	filas: Fila[];
}

export const abrirRepo = (ruta: string) => invoke<void>('abrir_repo', { ruta });
export const listarPistas = () => invoke<Pista[]>('listar_pistas');
export const listarAutores = () => invoke<string[]>('listar_autores');
export const cargarSurcos = (desde: number, filtro: Filtro) =>
	invoke<RespuestaSurcos>('cargar_surcos', { desde, filtro });
export const detalleSurco = (id: string) => invoke<DetalleSurco>('detalle_surco', { id });
export const traerLoNuevo = (rutas: string[]) => invoke<ResultadoFetch[]>('traer_lo_nuevo', { rutas });
