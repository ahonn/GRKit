# GRKit

Solo para RICOH GR III y GR III HDF con firmware 2.10.

GRKit es experimental y no tiene garantía. Si GRKit falla, la cámara puede bloquearse durante el arranque. Lee la [guía de recuperación](https://github.com/ahonn/grkit/blob/main/resources/RECOVERY.es.md) antes de instalarlo. Al instalar GRKit, aceptas las [condiciones de uso](https://github.com/ahonn/grkit/blob/main/resources/TERMS.es.md).

## Instalación

Desde Chrome o Edge en un ordenador, [grkit.app](https://grkit.app/es/) puede escribir GRKit en la tarjeta con un lector de tarjetas. Esto sustituye al paso 2.

1. Apaga la cámara.
2. Copia el contenido de `SD_ROOT`, no la carpeta en sí, en la raíz de la tarjeta SD. La raíz de la tarjeta tendrá entonces la carpeta `SCRIPT`.
3. Inserta la tarjeta. Mantén pulsado MENU mientras enciendes la cámara. Espera a que la cámara se apague sola.
4. Enciende la cámara con normalidad.

El paso 3 activa los scripts SD de la cámara: la cámara muestra Mode Set Command y Complete, y después se apaga sola. Si los scripts SD ya están activados, omite el paso 3.

![La pantalla Mode Set Command muestra Script - Enable y Complete.](images/modeset.png)

Tras la instalación, puedes borrar `00078350.588` y `DEVELOP.MOD` de la raíz de la tarjeta.

## Uso

Unos segundos después de encender la cámara, la pantalla de disparo muestra **GRKit** en la parte superior: GRKit se ha cargado. El primer arranque tras una instalación o actualización tarda más. Las fotos hechas antes de que GRKit se cargue no tienen los efectos de GRKit. En modo de disparo, pulsa la palanca ADJ y selecciona la sexta entrada, GRK.

![La página de GRKit muestra la lista de módulos y el efecto actual.](images/grkit-root.jpg)

Foto: [MIKI Yoshihito](https://www.flickr.com/photos/mujitra/53311001084/), [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/).

- **Film Look:** resalta un efecto para previsualizarlo en Live View y pulsa OK para conservarlo. Pulsa Fn para ajustar el efecto. No cambia los ajustes de Control de imagen de la cámara.
- **Encuadre:** XPan, 2,35:1, 16:9 y otras proporciones. Recorta las fotos JPEG, y los archivos DNG siguen siendo 3:2. Pulsa Fn para usar el encuadre solo como ayuda de composición o para configurar una máscara.
- **Guías:** líneas solo en la pantalla, no en la foto.
- **Impresión de fecha:** la fecha en la esquina inferior derecha de las fotos. Pulsa Fn para elegir el estilo de la fecha y la tipografía.
- **Glow:** Bloom y Halation, solo en fotos JPEG y sin previsualización en Live View.
- **Grano:** grano de película en las fotos. Pulsa Fn para elegir el tamaño del grano.

Todos los ajustes están también en la sección **GRKit**, al final de la pestaña Ajustes de personalización (icono C) de MENU. Cada módulo tiene una fila. Allí puedes activar o desactivar el módulo, marcar los efectos, proporciones o estilos que ADJ muestra en **Opciones**, ponerlos en tu orden en **Orden** y fijar el orden de los módulos en **Orden de ADJ**. GRKit conserva tus ajustes al apagar la cámara.

## Actualización

Desde Chrome o Edge en un ordenador, [grkit.app](https://grkit.app/es/) puede actualizar la tarjeta con un lector de tarjetas. Esto sustituye a los pasos 2 y 3.

1. Apaga la cámara.
2. Borra la carpeta `SCRIPT` de la tarjeta.
3. Copia la carpeta `SCRIPT` de `SD_ROOT` del paquete nuevo en la raíz de la tarjeta SD.
4. Enciende la cámara con normalidad. No hace falta mantener pulsado MENU.

GRKit guarda tus ajustes y efectos en la carpeta `GRKIT`, así que la actualización los conserva. Para actualizar desde GRKit 1.2, usa grkit.app, que conserva los ajustes y los efectos.

## Inicio rápido (opcional)

Con el firmware oficial, GRKit espera a que la cámara haya leído la tarjeta, unos 8 a 10 segundos después de encenderla. Con el firmware de arranque rápido, GRKit se carga de uno a dos segundos después de encenderla. El mismo paquete funciona con ambos firmwares. Sin el firmware de arranque rápido, GRKit tiene todas las funciones.

Crea el firmware de arranque rápido en la [página de Inicio rápido](https://grkit.app/es/fastboot/) de grkit.app. Selecciona el firmware oficial que descargaste de Ricoh y la página crea el firmware de arranque rápido. Instálalo como instalas una actualización oficial. La instalación actualiza el firmware de la cámara. Si la actualización se interrumpe, puede que la cámara no arranque. Para volver atrás, instala el firmware oficial de la misma versión.

## Solución de problemas

### La cámara inicia una actualización de firmware al mantener pulsado MENU

La raíz de la tarjeta contiene un archivo de firmware. Apaga la cámara, borra cada archivo `.bin` de la raíz de la tarjeta y repite el paso 3 de la instalación.

### La cámara no muestra Mode Set Command

- Mantén pulsado MENU y luego enciende la cámara.
- Copia el contenido de `SD_ROOT` en la raíz de la tarjeta, no dentro de `DCIM` ni de otra carpeta.

### GRK no aparece en ADJ

1. Espera unos segundos tras encender la cámara, hasta que la pantalla de disparo muestre **GRKit** en la parte superior.
2. Comprueba que la raíz de la tarjeta tiene la carpeta `SCRIPT`.
3. Si la tarjeta tiene `SCRIPT/GRKIT/INSTALL.ERR`, abre el menú de la cámara y comprueba que el paquete es para la versión de firmware de tu cámara (Información de cámara). Si lo es, envía un [informe de dispositivo](https://github.com/ahonn/grkit/issues/new?template=device-report.yml) con `INSTALL.ERR`, `GRKIT/REPORT.TXT` y `GRKIT/BOOT.TXT` si la tarjeta lo tiene.
4. GRKit solo funciona con el firmware oficial de Ricoh y con el firmware de arranque rápido de grkit.app.

### GRKit deja de funcionar después de formatear la tarjeta

Al formatear se borran GRKit y sus ajustes. Antes de formatear la tarjeta, copia la carpeta `GRKIT` a un ordenador. Después de formatear, copia de nuevo el contenido de `SD_ROOT` y luego devuelve la carpeta `GRKIT` a la raíz de la tarjeta.

## Eliminar GRKit

Desde Chrome o Edge en un ordenador, [grkit.app](https://grkit.app/es/) puede eliminar GRKit de la tarjeta con un lector de tarjetas, y también puede desactivar los scripts SD.

Apaga la cámara y borra las carpetas `SCRIPT` y `GRKIT` de la tarjeta.

El ajuste de scripts SD sigue activado. Para desactivarlo:

1. En https://grkit.app, descarga los archivos que desactivan los scripts SD de tu cámara.
2. Copia el contenido de `SD_ROOT` en la raíz de la tarjeta SD.
3. Inserta la tarjeta. Mantén pulsado MENU mientras enciendes la cámara. Espera a que la cámara se apague sola.
4. Borra `00078350.588` y `DEVELOP.MOD` de la raíz de la tarjeta.

Si la cámara se bloquea durante el arranque, consulta la [guía de recuperación](https://github.com/ahonn/grkit/blob/main/resources/RECOVERY.es.md).

GRKit no está afiliado a Ricoh. Código fuente y licencias: https://github.com/ahonn/grkit
