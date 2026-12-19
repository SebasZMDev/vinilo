import { describe, expect, it } from 'vitest';
import { destinosDeCambio } from './pistas';

const p = (nombre: string, remota = false, actual = false) => ({ nombre, punta: 'x', remota, actual });

describe('destinosDeCambio', () => {
	it('lista las locales menos la actual y las remotas que no tienen local', () => {
		const r = destinosDeCambio([
			p('main', false, true),
			p('qa'),
			p('origin/main', true),
			p('origin/qa', true),
			p('origin/feature/login', true)
		]);
		expect(r.map((x) => x.nombre)).toEqual(['qa', 'origin/feature/login']);
	});
});
