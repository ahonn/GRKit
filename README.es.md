# GRKit

[English](README.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | Español | [ไทย](README.th.md)

[![Tests](https://github.com/ahonn/grkit/actions/workflows/tests.yml/badge.svg)](https://github.com/ahonn/grkit/actions/workflows/tests.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue.svg)](LICENSE)

GRKit añade looks de película, recortes XPan y de otras proporciones, sello de fecha, resplandor y grano a las RICOH GR III, GR IIIx y GR IV. Se ejecuta desde la tarjeta SD y nunca escribe en el firmware. Si sacas la tarjeta, la cámara vuelve a su estado original.

[Instalar](https://grkit.app/es/install/) · [Documentación](https://grkit.app/es/docs/) · [App para el móvil](https://grkit.app/es/app/) · [Informar de un problema](https://tally.so/r/Z9jRgB)

<p>
  <img src="https://github.com/ahonn/grkit/raw/main/resources/images/grkit-root.es.jpg" alt="La página de GRKit en el menú ADJ" width="49%">
  <img src="https://github.com/ahonn/grkit/raw/main/resources/images/grkit-menu.es.jpg" alt="La sección de GRKit en la pestaña Personalizar de MENU" width="49%">
</p>

Foto: [MIKI Yoshihito](https://www.flickr.com/photos/mujitra/53311001084/), [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/).

## Funciones

- **Film Look**: looks de película como Portra 400 y Tri-X 400 con vista previa en directo, además de tus propias LUT y ajustes preestablecidos de Lightroom ([fuentes](effects/NOTICE.md)).
- **Encuadre**: fotos en XPan, 2,35:1, 16:9, 4:3, 5:4, 7:6, 1:1 o 3:4, o solo las líneas del encuadre.
- **Recorte**: recortes de 35, 40, 50 o 70 mm (de 50 a 100 mm en la GR IIIx).
- **Guías**: tercios, centro, proporción áurea, diagonales, espiral áurea o simetría dinámica.
- **Impresión de fecha**: la fecha sobre la foto en estilo clásico, matriz de puntos GR1s o GR II.
- **Glow**: bloom y halación de película alrededor de las luces brillantes, y detalles finos más suaves.
- **Borde**: un borde blanco o negro, fino, ancho o de estilo instantáneo, alrededor de la foto completa.
- **Grano**: grano de película en cuatro intensidades y cuatro tamaños, con el estilo de la cámara o con un estilo de película, y con polvo y rayas si quieres.
- **Flash**: compensación del flash, exposición según la distancia y un fondo más oscuro para el flash de la zapata.
- **Transferencia Wi-Fi**: envía las fotos reservadas en la cámara a un ordenador, con [LocalSend](https://localsend.org) por la Wi-Fi de casa o con AirDrop a un Mac.
- **Recetas**: guarda un look con los ajustes de la cámara como receta, o añade una desde [grkit.app](https://grkit.app), y cambia a ella en un solo paso.

## Cámaras compatibles

| Cámara | Probada en una cámara | Compatible |
| --- | --- | --- |
| GR III, GR III HDF | 2.10, 2.20 | 2.21 |
| GR IIIx, GR IIIx HDF | 1.60, 1.70 | 1.71 |
| GR IV, GR IV HDF | 1.11, 1.20 | 1.21 |
| GR IV Monochrome | 1.00 | 1.10, 1.11 |

En la GR IV Monochrome, Film Look solo muestra los looks en blanco y negro. No se admiten otros modelos ni versiones de firmware. Si GRKit no se carga en una cámara compatible, consulta la [guía de volcado del firmware](resources/DUMP.es.md).

## Instalación

> [!WARNING]
> GRKit es experimental. Úsalo bajo tu propia responsabilidad.
> Al instalarlo se activa el ajuste de scripts SD de la cámara, que sigue activado hasta que lo desactives. Si GRKit falla, la cámara puede bloquearse al arrancar, así que lee antes la [guía de recuperación](resources/RECOVERY.es.md).

Elige tu cámara, los módulos y los efectos en [grkit.app](https://grkit.app) y después:

- **Escribe en la tarjeta SD** desde Chrome o Edge en un ordenador. El sitio también puede actualizar o desinstalar GRKit y añadir o quitar módulos y efectos.
- **Descarga GRKit.zip** y sigue la guía en PDF que incluye ([GR III y GR IIIx](resources/INSTALLATION.es.md), [GR IV](resources/INSTALLATION-GR4.es.md)).

Solo la primera vez, mantén pulsado MENU mientras enciendes la cámara. Para actualizar desde un ZIP, sustituye la carpeta `SCRIPT` de la tarjeta. Tus ajustes se quedan en `GRKIT`. Al formatear la tarjeta se elimina GRKit, así que copia antes `GRKIT` a un ordenador.

## Uso

Pulsa la palanca ADJ mientras fotografías y elige el sexto elemento, GRK. GRKit tarda de 8 a 10 segundos en cargarse tras encender la cámara, y más en la GR IV o en el primer arranque después de instalar o actualizar. Hasta entonces, la cámara usa sus propios ajustes. Todos los ajustes están en la sección GRKit, al final de la pestaña Personalizar de MENU.

**Inicio rápido:** con el [firmware de arranque rápido](resources/FASTBOOT.es.md), opcional, el mismo paquete de GRKit se carga poco después de encender la cámara. Lo creas en la [página de Inicio rápido](https://grkit.app/es/fastboot/) de grkit.app a partir del firmware oficial de Ricoh y lo instalas como una actualización de firmware. GRKit en sí nunca escribe en el firmware.

## App para el móvil

La app de GRKit para iPhone ([App Store](https://apps.apple.com/app/id6839017720)) y Android ([Google Play](https://play.google.com/store/apps/details?id=studio.techflow.grkit.android)) actualiza GRKit, gestiona los looks, las recetas y los módulos, y cambia los ajustes a través de la Wi-Fi de la cámara. La primera instalación no se puede hacer desde la app, así que instala antes GRKit en la tarjeta.

## Ayuda

- **GRK no aparece**: sigue [estos pasos](https://grkit.app/es/docs/grk-not-showing/).
- **Sigue sin funcionar o tienes una pregunta**: usa el [formulario de soporte](https://tally.so/r/Z9jRgB).
- **Has probado GRKit en tu cámara**: envía un [informe de dispositivo](https://github.com/ahonn/grkit/issues/new?template=device-report.yml), tanto si funcionó como si no, sobre todo con firmware que aún no se ha probado en una cámara. Adjunta `GRKIT/REPORT.TXT`, `GRKIT/BOOT.TXT` y `SCRIPT/GRKIT/INSTALL.ERR` (si existe).
- **Quieres una función nueva**: propónla o vota en el [tablero de opiniones](https://grkit.userjot.com).

## Desarrollo

Para compilar GRKit desde el código fuente o proponer un cambio, consulta [CONTRIBUTING.md](CONTRIBUTING.md). Estos documentos están en inglés:

- [Architecture](docs/architecture.md)
- [Writing a module](docs/modules.md) y la [referencia de módulos](docs/module-reference.md)
- [Fast-boot firmware](docs/fastboot.md): la interfaz de scripts para los scripts SD
- [Wi-Fi service](docs/wifi-service.md)
- [Release process](docs/releasing.md)
- [Effects](effects/README.md)
- [Web site](web/README.md)

Si te gusta GRKit, puedes [invitarme a un café](https://buymeacoffee.com/yuexunjiang).

## Licencia

El código está bajo la [GNU Affero General Public License v3.0](LICENSE) (AGPL-3.0-only). Si distribuyes una versión modificada, o la ofreces a otras personas a través de una red, debes publicar su código fuente bajo la misma licencia. Cada paquete incluye `LICENSES.md` con las licencias de sus archivos.

- Los efectos están bajo CC BY-SA 4.0 o MIT. Consulta [effects/NOTICE.md](effects/NOTICE.md).
- El texto del menú y de la vista en directo usa [Roboto Condensed](https://github.com/googlefonts/roboto-classic) bajo la [licencia SIL Open Font 1.1](crates/grkit-core/assets/RobotoCondensed-LICENSE.txt).
- El ajuste de efectos está portado de [gr3-film-mods](https://github.com/idontknownihil/gr3-film-mods) bajo la [licencia MIT](crates/grkit-core/GR3_FILM_MODS_LICENSE.txt).
- El grano de película sigue el modelo de grano de [spektrafilm](https://github.com/andreavolpato/spektrafilm).

RICOH y GR son marcas comerciales de Ricoh Company, Ltd. Los nombres de las películas son marcas comerciales de sus respectivos propietarios. GRKit es un proyecto independiente y no está afiliado a Ricoh ni a ningún fabricante de película. El nombre, el logotipo y el icono de la app de GRKit no están cubiertos por la AGPL. No los uses en tu propia versión o app.
