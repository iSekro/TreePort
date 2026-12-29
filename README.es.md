# TreePort en español

Comprueba si una rama de Git contiene rutas problemáticas para Windows sin cambiar de rama ni abrir los archivos del proyecto.

## Primera prueba

Con Git y Rust estable instalados, abre una terminal y ejecuta

```sh
cargo install --locked --git https://github.com/iSekro/TreePort.git treeport
treeport --demo
```

El ejemplo detecta dos problemas. Windows reserva el nombre `AUX` incluso con extensión. Además, `App.rs` y `app.rs` pueden ocupar la misma ruta. Renombra `AUX.txt` a `auxiliary.txt` y usa nombres descriptivos distintos para los dos archivos Rust.

## Revisar tu proyecto

- Ejecuta `treeport` después de `git add` para revisar todo el índice.
- Usa `treeport --rev HEAD` para inspeccionar el último commit.
- Si falla la extracción, usa `git clone --no-checkout <url>`, entra al directorio y ejecuta `treeport --rev HEAD`.
- Añade `--json` para automatizar el análisis o `--max-path 200` para limitar la longitud relativa en unidades UTF-16.

El código de salida es **0** si no hay hallazgos, **1** si se detectan problemas y **2** si falla Git o la entrada. La demostración devuelve 1 intencionalmente.

La comparación de mayúsculas es aproximada. La herramienta no revisa el contenido de submódulos, destinos de enlaces simbólicos ni la configuración del disco. Consulta las [reglas y pruebas](README.md).
