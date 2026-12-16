import { describe, expect, it } from 'vitest';
import type { Pista } from '../api';
import {
	REPOSO,
	UMBRAL_ARRASTRE,
	cancelar,
	destinoValido,
	mover,
	presionar,
	puedeArrastrar,
	soltar,
	velocidadAutoscroll
} from './arrastre';

const p = (nombre: string, remota = false): Pista => ({ nombre, punta: 'x', remota, actual: false });

describe('arrastre', () => {
	it('solo se arrastran pistas locales', () => {
		expect(puedeArrastrar(p('a'))).toBe(true);
		expect(puedeArrastrar(p('origin/a', true))).toBe(false);
		expect(puedeArrastrar(null)).toBe(false);
		expect(presionar(p('origin/a', true), 0, 0)).toEqual(REPOSO);
	});

	it('el umbral separa clic de arrastre', () => {
		let e = presionar(p('a'), 10, 10);
		expect(e.fase).toBe('posible');
		e = mover(e, 10 + UMBRAL_ARRASTRE - 1, 10);
		expect(e.fase).toBe('posible');
		// soltar sin pasar el umbral = clic normal
		expect(soltar(e, p('b')).fase).toBe('ninguno');
		e = mover(e, 10 + UMBRAL_ARRASTRE, 10);
		expect(e.fase).toBe('arrastrando');
	});

	it('suelta sobre destino valido', () => {
		const e = mover(presionar(p('a'), 0, 0), 20, 0);
		const r = soltar(e, p('b'));
		expect(r).toMatchObject({ fase: 'soltado', destino: { nombre: 'b' } });
	});

	it('no se suelta sobre si misma ni sobre remota ni sobre nada', () => {
		const e = mover(presionar(p('a'), 0, 0), 20, 0);
		expect(destinoValido(p('a'), p('a'))).toBe(false);
		expect(destinoValido(p('a'), p('origin/b', true))).toBe(false);
		expect(soltar(e, p('a')).fase).toBe('cancelado');
		expect(soltar(e, p('origin/b', true)).fase).toBe('cancelado');
		expect(soltar(e, null).fase).toBe('cancelado');
	});

	it('Escape cancela', () => {
		const e = mover(presionar(p('a'), 0, 0), 20, 0);
		expect(cancelar(e).fase).toBe('cancelado');
		expect(cancelar(presionar(p('a'), 0, 0)).fase).toBe('cancelado');
		expect(cancelar(REPOSO)).toEqual(REPOSO);
	});

	it('autoscroll solo cerca de los bordes', () => {
		expect(velocidadAutoscroll(100, 300)).toBe(0);
		expect(velocidadAutoscroll(2, 300)).toBeLessThan(0);
		expect(velocidadAutoscroll(298, 300)).toBeGreaterThan(0);
	});
});
