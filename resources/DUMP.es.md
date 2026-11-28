# Herramienta de volcado del firmware

La herramienta de volcado del firmware copia en la tarjeta SD la imagen del firmware que ejecuta la cámara desde la memoria. El desarrollador usa esta imagen para dar soporte a una versión de firmware que GRKit aún no conoce.

La herramienta solo lee la memoria. No modifica la cámara, el firmware ni los ajustes de la cámara. Los archivos contienen solo firmware de Ricoh. No contienen fotos ni datos personales.

Para RICOH GR III, GR IIIx, GR IV y sus modelos HDF. Un único ZIP sirve para todas las cámaras.

## Antes de empezar

- Los scripts SD deben estar activados. La instalación de GRKit los activa. Si no instalaste GRKit, haz primero el paso 3 de la guía de instalación de tu cámara.
- Mientras la herramienta está en la tarjeta, GRKit no se carga.
- Usa una batería cargada.

## Obtener la herramienta

Descarga `GRKit-<version>-dump.zip` de la [última versión publicada](https://github.com/ahonn/grkit/releases/latest). El enlace Firmware dump tool, al final de https://grkit.app, da el mismo archivo.

## Volcar el firmware

1. Apaga la cámara. Quita la tarjeta.
2. Copia la carpeta `SCRIPT` de la tarjeta a tu ordenador como copia de seguridad.
3. Copia el contenido de `SD_ROOT` del ZIP en la raíz de la tarjeta. Sustituye `SCRIPT/STARTUP.TTL`.
4. Inserta la tarjeta. Enciende la cámara con normalidad. No mantengas pulsado MENU.
5. Espera 2 minutos. Después apaga la cámara.
6. En un ordenador, abre `SCRIPT/GRDUMP` en la tarjeta.

Si la carpeta tiene `DUMP.OK`, el volcado está completo. La carpeta también tiene `RTOS.BIN`, de unos 20 MB, e `INFO.TXT`.

Si la carpeta tiene `DUMP.ERR`, el volcado ha fallado. `DUMP.ERR` contiene el código de error. Envía la carpeta de todos modos.

Si la carpeta no tiene ninguno de los dos archivos, la cámara no ejecutó la herramienta. Comprueba que los scripts SD están activados. Después repite los pasos 4 a 6.

## Enviar los archivos

1. Comprime la carpeta `SCRIPT/GRDUMP` en un ZIP.
2. Adjunta el ZIP a un [issue de GitHub](https://github.com/ahonn/grkit/issues). Indica el modelo de la cámara y la versión del firmware.

Si el desarrollador pidió el volcado en un issue, adjunta el ZIP a ese issue.

## Restaurar la tarjeta

1. Borra la carpeta `SCRIPT` de la tarjeta.
2. Copia en la tarjeta la carpeta `SCRIPT` de tu copia de seguridad.

GRKit se vuelve a cargar en el siguiente arranque.
