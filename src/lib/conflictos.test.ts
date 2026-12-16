import { describe, expect, it } from 'vitest';
import type { Trozo } from './api';
import { bloquesSinDecidir, componerArchivo, resultadoDeBloque } from './conflictos';

const bloque = (nuestro: string, suyo: string): Extract<Trozo, { tipo: 'conflicto' }> => ({
	tipo: 'conflicto',
	nuestro,
	suyo,
	base: null
});
const comun = (texto: string): Trozo => ({ tipo: 'comun', texto });

describe('resultadoDeBloque', () => {
	const b = bloque('a\n', 'b\n');
	it('nuestro y suyo', () => {
		expect(resultadoDeBloque(b, 'nuestro')).toBe('a\n');
		expect(resultadoDeBloque(b, 'suyo')).toBe('b\n');
	});
	it('ambos: nuestro y luego suyo', () => {
		expect(resultadoDeBloque(b, 'ambos')).toBe('a\nb\n');
	});
	it('ambos añade el salto que falta (LF)', () => {
		expect(resultadoDeBloque(bloque('a', 'b'), 'ambos')).toBe('a\nb');
	});
	it('ambos usa CRLF si el archivo lo usa y no altera el contenido', () => {
		expect(resultadoDeBloque(bloque('a\r\nx', 'b\r\n'), 'ambos')).toBe('a\r\nx\r\nb\r\n');
		expect(resultadoDeBloque(bloque('a\r\n', 'b\r\n'), 'ambos')).toBe('a\r\nb\r\n');
	});
	it('ambos con un lado vacío no inventa saltos', () => {
		expect(resultadoDeBloque(bloque('', 'b'), 'ambos')).toBe('b');
		expect(resultadoDeBloque(bloque('a', ''), 'ambos')).toBe('a');
	});
	it('editado devuelve el texto tal cual', () => {
		expect(resultadoDeBloque(b, { editado: 'x\r\ny' })).toBe('x\r\ny');
	});
});

describe('componerArchivo y bloquesSinDecidir', () => {
	const trozos: Trozo[] = [comun('uno\r\n'), bloque('N1\r\n', 'S1\r\n'), comun('dos\r\n'), bloque('N2\r\n', 'S2\r\n'), comun('fin')];

	it('compone varios bloques en orden', () => {
		expect(componerArchivo(trozos, ['nuestro', { editado: 'E\r\n' }])).toBe('uno\r\nN1\r\ndos\r\nE\r\nfin');
		expect(componerArchivo(trozos, ['suyo', 'ambos'])).toBe('uno\r\nS1\r\ndos\r\nN2\r\nS2\r\nfin');
	});
	it('lanza si falta una decisión', () => {
		expect(() => componerArchivo(trozos, ['nuestro', undefined])).toThrow();
	});
	it('lista los bloques sin decidir por índice de trozo', () => {
		expect(bloquesSinDecidir(trozos, [])).toEqual([1, 3]);
		expect(bloquesSinDecidir(trozos, ['suyo'])).toEqual([3]);
		expect(bloquesSinDecidir(trozos, ['suyo', 'nuestro'])).toEqual([]);
	});
});
