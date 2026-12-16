import { describe, it, expect } from 'vitest';
import type { Pista } from '../api';
import { disponerEtiquetas, etiquetasPorSurco, PADDING_CHIP, SEPARACION_CHIP } from './etiquetas';

const p = (nombre: string, punta = 'a', extra: Partial<Pista> = {}): Pista => ({
	nombre,
	punta,
	remota: false,
	actual: false,
	...extra
});
// 1 px por carácter
const medir = (t: string) => t.length;

describe('etiquetasPorSurco', () => {
	it('sin_pistas_mapa_vacio', () => {
		expect(etiquetasPorSurco([]).size).toBe(0);
	});
	it('agrupa_por_punta', () => {
		const m = etiquetasPorSurco([p('x', 'a'), p('y', 'b'), p('z', 'a')]);
		expect(m.get('a')!.map((q) => q.nombre)).toEqual(['x', 'z']);
		expect(m.get('b')!.length).toBe(1);
	});
	it('orden_actual_locales_remotas', () => {
		const m = etiquetasPorSurco([
			p('origin/b', 'a', { remota: true }),
			p('z'),
			p('main', 'a', { actual: true }),
			p('a'),
			p('origin/a', 'a', { remota: true })
		]);
		expect(m.get('a')!.map((q) => q.nombre)).toEqual(['main', 'a', 'z', 'origin/a', 'origin/b']);
	});
});

describe('disponerEtiquetas', () => {
	const extra = PADDING_CHIP * 2;
	it('sin_pistas_vacio', () => {
		expect(disponerEtiquetas(medir, [], 0, 100)).toEqual([]);
	});
	it('coloca_con_padding_y_separacion', () => {
		const r = disponerEtiquetas(medir, [p('abc'), p('de')], 10, 200);
		expect(r.map((q) => [q.x, q.ancho])).toEqual([
			[10, 3 + extra],
			[10 + 3 + extra + SEPARACION_CHIP, 2 + extra]
		]);
	});
	it('recorta_con_elipsis', () => {
		const r = disponerEtiquetas(medir, [p('abcdefghijklmnopqrstuvwxyz')], 0, 12 + 20);
		expect(r).toHaveLength(1);
		expect(r[0].texto.endsWith('…')).toBe(true);
		expect(r[0].ancho).toBeLessThanOrEqual(32);
	});
	it('colapsa_sobrante_en_mas_n', () => {
		const r = disponerEtiquetas(medir, [p('aaaa'), p('bbbb'), p('cccc'), p('dddd')], 0, 40);
		const ult = r[r.length - 1];
		expect(ult.pista).toBeNull();
		expect(ult.texto).toMatch(/^\+\d+$/);
		const visibles = r.filter((q) => q.pista).length;
		expect(visibles + ult.ocultas!.length).toBe(4);
		expect(ult.x + ult.ancho).toBeLessThanOrEqual(40);
	});
	it('espacio_cero_no_dibuja', () => {
		expect(disponerEtiquetas(medir, [p('a')], 0, 0)).toEqual([]);
	});
});
