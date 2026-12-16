# Pruebas manuales de la interfaz

Para revisar a mano lo que los tests no ven. **Usa un repositorio de práctica, no uno del trabajo**: la mesa y las pistas escriben de verdad.

## Preparar el repo de práctica

```
mkdir C:\Practica\vinilo-prueba && cd C:\Practica\vinilo-prueba
git init -b main
echo uno > a.txt && git add . && git commit -m "primero"
echo dos >> a.txt && git commit -am "segundo"
git switch -c otra && echo x > b.txt && git add . && git commit -m "en otra pista"
git switch main
```

Abre `target\release\vinilo.exe`. Anota qué falla, con una línea cada vez.

## Lista corta

1. **Abrir:** agrega la carpeta `C:\Practica`. ¿Aparece `vinilo-prueba`? ¿Se abre el grafo con 3 surcos y dos pistas?
2. **Filtros:** filtra por la pista `otra` y luego quita el filtro. ¿El grafo vuelve completo?
3. **Detalle:** haz clic en un surco. ¿Muestra autor, mensaje, archivos y diff legible?
4. **Mesa de trabajo:** edita `a.txt` y crea `c.txt`. Abre la mesa: ¿salen los dos? Prepara `a.txt`, mira su diff, quítalo y vuélvelo a preparar.
5. **Hacer surco:** intenta con mensaje vacío (debe rechazar); luego con mensaje. ¿El grafo suma el surco nuevo?
6. **Nada preparado:** vuelve a intentar hacer surco sin preparar nada. Debe avisar con claridad.
7. **Pistas:** crea `prueba` y pásate a ella. Cambia de pista con un archivo editado sin guardar: debe rechazar con un mensaje comprensible, sin perder el cambio.
8. **Borrar:** borra una pista ya mezclada (debe poder) y una con surcos propios sin mezclar (debe rechazar). Pide confirmación antes de borrar.
9. **Mezclar sin conflicto:** desde `main`, mezcla `otra`. ¿El grafo muestra la mezcla?
10. **Mezclar con conflicto:** edita la misma línea de `a.txt` en dos pistas, mezcla una en la otra. Debe avisar los archivos en conflicto y dejar el repo limpio (`git status` sin mezcla en curso).
11. **Traer lo nuevo:** en un repo sin remoto debe decir que no tiene remoto, sin romper nada.
12. **Interfaz:** con el panel de pistas abierto, ¿el encabezado se mantiene del mismo alto? ¿Se lee bien la mezcla con mensajes largos? ¿Hay textos cortados o colores raros?

## Al terminar

Borra `C:\Practica` a mano si ya no lo quieres. Dime qué punto falló y lo arreglo.
