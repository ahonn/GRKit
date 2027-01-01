# Inicio rápido

Con el firmware oficial, GRKit se carga de 8 a 10 segundos después de encender la cámara, porque espera a que la cámara haya leído la tarjeta SD. El firmware de arranque rápido permite que GRKit se cargue poco después de encender la cámara. Es opcional. GRKit funciona igual sin él, y el mismo paquete de GRKit funciona con ambos firmwares.

El firmware de arranque rápido es el firmware oficial de Ricoh de tu cámara con tres pequeños cambios que hacen que los scripts SD se inicien antes. La página lo crea a partir del archivo oficial que hay en tu dispositivo. No se sube nada.

## Antes de empezar

> [!WARNING]
> Para instalar el firmware de arranque rápido, actualizas la cámara con un archivo de firmware que Ricoh no ha creado. Si la actualización se interrumpe, puede que la cámara no arranque. La GR III y la GR IIIx guardan una sola copia del firmware.

- La página crea el firmware de arranque rápido de GR III 2.10, 2.20, 2.21 y 2.22, GR IIIx 1.60, 1.70, 1.71 y 1.72, y GR IV 1.11, 1.20 y 1.21, también para sus modelos HDF, y de GR IV Monochrome 1.10 y 1.11. Usa la última versión si puedes. Una cámara con una versión anterior instala el firmware de arranque rápido de una versión posterior como actualización. El firmware de fábrica de las cámaras GR IV 30th Anniversary Edition no es compatible.
- Ricoh puede negarse a prestar servicio de garantía o reparación a una cámara que haya usado firmware modificado.
- Lee las [condiciones de uso](TERMS.es.md).

## Crear el firmware de arranque rápido

1. En el sitio web de Ricoh, descarga el firmware más reciente de tu cámara. Es un archivo ZIP. Una cámara que aún tenga una versión anterior de la lista de arriba puede usar su ZIP oficial: la página lo enlaza en Versiones anteriores.
2. Abre la [página de Inicio rápido](https://grkit.app/es/fastboot/) de grkit.app. Selecciona el archivo ZIP.
3. La página descarga el firmware de arranque rápido. El archivo tiene el mismo nombre que el archivo de firmware oficial.

Si la página dice que el archivo no es un archivo de firmware oficial, vuelve a descargarlo de Ricoh. La página solo acepta el archivo oficial de una cámara y una versión compatibles.

## Instalar el firmware de arranque rápido

1. Carga la batería por completo.
2. Copia tus fotos de la tarjeta SD. Copia el archivo del firmware de arranque rápido en la raíz de la tarjeta. Borra los demás archivos `.bin` de la raíz de la tarjeta.
3. Apaga la cámara. Mantén pulsado MENU y pulsa el botón de encendido. Sigue las instrucciones de la pantalla.
4. No apagues la cámara ni abras la tapa de la batería hasta que la actualización haya terminado.
5. Enciende la cámara sin GRKit. Comprueba que hace fotos y que las reproduce.
6. Borra el archivo de firmware de la tarjeta. Después instala la última versión de GRKit como de costumbre.

Resultado esperado: tras encender la cámara, GRK aparece en ADJ mucho antes que antes.

## Volver al firmware oficial

Instala el archivo de firmware oficial de la misma versión, de la misma forma que el firmware de arranque rápido. Una actualización oficial posterior también sustituye al firmware de arranque rápido.
