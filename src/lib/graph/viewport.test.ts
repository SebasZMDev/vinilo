import { describe, it, expect } from 'vitest';
import { filasVisibles } from './viewport';

describe('filasVisibles', () => {
	it('visibles_al_inicio', () => {
		expect(filasVisibles(0, 100, 20, 1000)).toEqual({ desde: 0, hasta: 10 });
	});
	it('visibles_en_medio_con_margen', () => {
		// fila 50 a 54 visibles (scrollTop 1000, alto 100, fila 20), margen 5
		expect(filasVisibles(1000, 100, 20, 1000)).toEqual({ desde: 45, hasta: 60 });
	});
	it('no_pasa_del_total', () => {
		expect(filasVisibles(1900, 100, 20, 100)).toEqual({ desde: 90, hasta: 100 });
	});
	it('total_cero_da_rango_vacio', () => {
		expect(filasVisibles(0, 100, 20, 0)).toEqual({ desde: 0, hasta: 0 });
	});
	it('scrollTop_negativo_se_trata_como_cero', () => {
		expect(filasVisibles(-500, 100, 20, 1000)).toEqual({ desde: 0, hasta: 10 });
	});
	it('altoVista_cero_da_solo_margen', () => {
		expect(filasVisibles(200, 0, 20, 1000)).toEqual({ desde: 5, hasta: 15 });
	});
	it('scroll_mas_alla_del_final_no_invierte_el_rango', () => {
		const r = filasVisibles(99999, 100, 20, 10);
		expect(r.desde).toBeLessThanOrEqual(r.hasta);
		expect(r.hasta).toBe(10);
	});
	it('altoFila_invalido_da_vacio', () => {
		expect(filasVisibles(0, 100, 0, 10)).toEqual({ desde: 0, hasta: 0 });
	});
});
