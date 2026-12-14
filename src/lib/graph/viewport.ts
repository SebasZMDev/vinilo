/** Rango de filas a dibujar: `desde` incluido, `hasta` exclusivo. */
export function filasVisibles(
	scrollTop: number,
	altoVista: number,
	altoFila: number,
	total: number,
	margen = 5
): { desde: number; hasta: number } {
	if (!(total > 0) || !(altoFila > 0)) return { desde: 0, hasta: 0 };
	const top = Math.max(0, Number.isFinite(scrollTop) ? scrollTop : 0);
	const alto = Math.max(0, Number.isFinite(altoVista) ? altoVista : 0);
	const primera = Math.floor(top / altoFila);
	const ultima = Math.ceil((top + alto) / altoFila);
	const hasta = Math.min(total, ultima + margen);
	const desde = Math.max(0, Math.min(primera - margen, hasta));
	return { desde, hasta };
}
