import { describe, it, expect } from 'vitest';
import { agregarRepo, quitarRepo, cargarLista, guardarLista, type Almacen } from './repos';

function falso(inicial: Record<string, string> = {}): Almacen & { datos: Record<string, string> } {
	const datos = { ...inicial };
	return {
		datos,
		getItem: (k) => (k in datos ? datos[k] : null),
		setItem: (k, v) => {
			datos[k] = v;
		}
	};
}

describe('agregarRepo', () => {
	it('agrega_una_ruta_nueva', () => {
		expect(agregarRepo([], 'D:/Dev/a')).toEqual(['D:/Dev/a']);
	});
	it('no_duplica_la_misma_ruta', () => {
		expect(agregarRepo(['D:/Dev/a'], 'D:/Dev/a')).toEqual(['D:/Dev/a']);
	});
	it('normaliza_separadores_y_barra_final', () => {
		expect(agregarRepo([], 'D:\\Dev\\a\\')).toEqual(['D:/Dev/a']);
		expect(agregarRepo(['D:/Dev/a'], 'D:\\Dev\\a\\')).toEqual(['D:/Dev/a']);
	});
	it('ignora_mayusculas_al_comparar', () => {
		expect(agregarRepo(['D:/Dev/Alpha'], 'd:/dev/alpha/')).toEqual(['D:/Dev/Alpha']);
	});
	it('no_muta_la_lista_original', () => {
		const l = ['D:/x'];
		agregarRepo(l, 'D:/y');
		expect(l).toEqual(['D:/x']);
	});
	it('ignora_rutas_vacias', () => {
		expect(agregarRepo(['D:/x'], '  ')).toEqual(['D:/x']);
	});
});

describe('quitarRepo', () => {
	it('quita_sin_importar_separadores_ni_mayusculas', () => {
		expect(quitarRepo(['D:/Dev/a', 'D:/Dev/b'], 'd:\\dev\\A\\')).toEqual(['D:/Dev/b']);
	});
	it('ruta_que_no_esta_deja_la_lista_igual', () => {
		expect(quitarRepo(['D:/Dev/a'], 'D:/otra')).toEqual(['D:/Dev/a']);
	});
});

describe('cargarLista / guardarLista', () => {
	it('ida_y_vuelta', () => {
		const a = falso();
		guardarLista(['D:/a', 'D:/b'], a);
		expect(cargarLista(a)).toEqual(['D:/a', 'D:/b']);
	});
	it('json_corrupto_da_lista_vacia', () => {
		expect(cargarLista(falso({ 'vinilo.repos': '{no es json' }))).toEqual([]);
	});
	it('json_con_otra_forma_da_lista_vacia_o_filtra_no_textos', () => {
		expect(cargarLista(falso({ 'vinilo.repos': '{"a":1}' }))).toEqual([]);
		expect(cargarLista(falso({ 'vinilo.repos': '["D:/a",3,null]' }))).toEqual(['D:/a']);
	});
	it('sin_nada_guardado_da_lista_vacia', () => {
		expect(cargarLista(falso())).toEqual([]);
	});
	it('solo_guarda_rutas', () => {
		const a = falso();
		guardarLista(['D:/a'], a);
		expect(a.datos['vinilo.repos']).toBe('["D:/a"]');
	});
});
