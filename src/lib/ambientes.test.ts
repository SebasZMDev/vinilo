import { describe, expect, it } from 'vitest';
import { esperaDeMezcla, palabraDeConfirmacion, rolDe, textoEtiqueta } from './ambientes';

const p = (nombre: string, remota = false) => ({ nombre, remota, punta: 'x', actual: false });

describe('ambientes', () => {
	it('reconoce el rol de cada rama, local o remota', () => {
		expect(rolDe(p('master'))).toBe('main');
		expect(rolDe(p('origin/release/1.2', true))).toBe('release');
		expect(rolDe(p('develop'))).toBe('develop');
		expect(rolDe(p('origin/integration', true))).toBe('integration');
		expect(rolDe(p('feature/main'))).toBeNull();
	});
	it('pone el ambiente en la etiqueta', () => {
		expect(textoEtiqueta(p('main'))).toBe('main · prod');
		expect(textoEtiqueta(p('integration'))).toBe('integration · dev');
		expect(textoEtiqueta(p('feature/x'))).toBe('feature/x');
	});
	it('pide escribir el nombre solo en main y release', () => {
		expect(palabraDeConfirmacion(p('master'))).toBe('master');
		expect(palabraDeConfirmacion(p('release/1.2'))).toBe('release');
		expect(palabraDeConfirmacion(p('develop'))).toBeNull();
	});
	it('espera 5 s en main y release, 3 en el resto', () => {
		expect(esperaDeMezcla(p('main'))).toBe(5);
		expect(esperaDeMezcla(p('release'))).toBe(5);
		expect(esperaDeMezcla(p('develop'))).toBe(3);
	});
});
