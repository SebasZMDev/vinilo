import { describe, expect, it } from 'vitest';
import { agrupar, borrarGrupo, cargarGrupos, crearGrupo, guardarGrupos, moverRepo, plegar, sinGrupos } from './grupos';

const repos = ['D:/a/web-front', 'D:/a/reportes', 'D:/a/suelto'];
const vacio = sinGrupos();

describe('grupos', () => {
	it('sin grupos devuelve una sola sección sin nombre', () => {
		expect(agrupar(repos, vacio)).toEqual([{ nombre: null, repos, plegado: false }]);
	});
	it('mueve un repo a un grupo sin importar separadores ni mayúsculas', () => {
		const e = moverRepo(crearGrupo(vacio, ' Tienda web '), 'd:\\a\\WEB-front', 'Tienda web');
		expect(agrupar(repos, e)).toEqual([
			{ nombre: 'Tienda web', repos: ['D:/a/web-front'], plegado: false },
			{ nombre: null, repos: ['D:/a/reportes', 'D:/a/suelto'], plegado: false }
		]);
	});
	it('no crea grupos vacíos de nombre ni repetidos', () => {
		const e = crearGrupo(vacio, 'Reportes');
		expect(crearGrupo(e, 'reportes').grupos).toEqual(['Reportes']);
		expect(crearGrupo(e, '   ').grupos).toEqual(['Reportes']);
	});
	it('al borrar un grupo sus repos vuelven a sin grupo', () => {
		const e = moverRepo(crearGrupo(vacio, 'X'), repos[0], 'X');
		expect(agrupar(repos, borrarGrupo(e, 'X'))).toEqual(agrupar(repos, vacio));
	});
	it('saca un repo del grupo y pliega un grupo', () => {
		let e = moverRepo(crearGrupo(vacio, 'X'), repos[0], 'X');
		expect(agrupar(repos, moverRepo(e, repos[0], null))[1].repos).toEqual(repos);
		e = plegar(e, 'X');
		expect(agrupar(repos, e)[0].plegado).toBe(true);
	});
	it('se guarda y se recupera; lo corrupto queda vacío', () => {
		const datos: Record<string, string> = {};
		const a = { getItem: (k: string) => datos[k] ?? null, setItem: (k: string, v: string) => void (datos[k] = v) };
		const e = moverRepo(crearGrupo(vacio, 'X'), repos[0], 'X');
		guardarGrupos(e, a);
		expect(cargarGrupos(a)).toEqual(e);
		datos['vinilo.grupos'] = '{roto';
		expect(cargarGrupos(a)).toEqual(vacio);
	});
});
