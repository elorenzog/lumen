<p align="center">
  <img src="docs/assets/github-banner.png" alt="Lumen — Biblia e Himnario Adventista para proyectar en el culto. Vista de Génesis 1 en Windows x64." width="100%" />
</p>

<p align="center">
  <a href="https://github.com/elorenzog/lumen/releases/latest"><img src="https://img.shields.io/github/v/release/elorenzog/lumen?label=versi%C3%B3n&color=3A4D8F" alt="Última versión" /></a>
  <img src="https://img.shields.io/badge/Windows-x64-203B61" alt="Windows de 64 bits" />
  <a href="https://github.com/elorenzog/lumen/releases"><img src="https://img.shields.io/github/downloads/elorenzog/lumen/total?label=descargas&color=3A4D8F" alt="Descargas" /></a>
</p>

# Lumen · Biblia e Himnario Adventista

**Lumen te permite preparar el culto y proyectar pasajes bíblicos e himnos desde una misma aplicación.** Puedes dejar un versículo en pantalla mientras buscas el siguiente, organizar las lecturas y los cantos de antemano o controlar la proyección desde el teléfono.

**[Descargar para Windows x64](https://github.com/elorenzog/lumen/releases/latest)** · [Primer ensayo](#primer-ensayo) · [Atajos](#atajos) · [Pedir ayuda](https://github.com/elorenzog/lumen/issues)

> **¿Qué incluye?** Dos Biblias listas para leer y el catálogo de los 613 himnos del Himnario Adventista de 2009. Para reproducir los himnos necesitas tus propios videos MKV. Puedes leer y proyectar el contenido local sin Internet.

## Contenido

| Si quieres… | Ve a… |
| --- | --- |
| Probar Lumen por primera vez | [Instalación](#instalacion) · [Primer ensayo](#primer-ensayo) |
| Preparar la computadora de la iglesia | [Pantallas y bienvenida](#pantallas) · [Importar Biblias](#importar-biblias) · [Vincular videos](#himnario) |
| Preparar las lecturas y los cantos | [Biblia](#biblia) · [Diseño de versículos](#diseno) · [Programa del culto](#programa) |
| Dirigir la proyección | [Controles en vivo](#en-vivo) · [Control remoto](#remoto) · [Atajos](#atajos) |
| Mantener Lumen al día | [Actualizaciones](#actualizaciones) · [Datos y respaldo](#datos) · [Problemas frecuentes](#ayuda) |
| Trabajar con el código | [Desarrollo, pruebas y publicación](#desarrollo) |

<a id="instalacion"></a>
## ⬇️ Instalación

1. Abre la [última versión estable](https://github.com/elorenzog/lumen/releases/latest) y busca **Assets** al final de la publicación.
2. Descarga el archivo que termina en **`-x64.msi`**, por ejemplo, `LUMEN-1.0.3-x64.msi`. El archivo `.sig` es la firma que usa el actualizador. Los archivos *Source code* contienen el código del proyecto.
3. Abre el MSI y sigue las instrucciones. Lumen se instala para tu usuario de Windows.
4. Abre el menú **Inicio**. Encontrarás **Lumen** para el culto y **Ensayo de proyección** para practicar en una sola pantalla.

En Lumen, **¿Cómo funciona?** abre una guía interactiva de cinco pasos. En **Configuración → General** puedes elegir el tema y el tamaño de la interfaz. Estos ajustes no cambian el tamaño de los versículos proyectados.

<a id="primer-ensayo"></a>
## 🎬 Primer ensayo

Prueba esta secuencia en casa antes de conectar el proyector. Solo necesitas una pantalla.

1. Abre **Ensayo de proyección** desde Inicio. Verás la consola y una ventana independiente que representa lo que verá la congregación.
2. En la consola, abre **Biblia**, pulsa **Ctrl + L**, escribe `Juan 3:16` y selecciona el resultado.
3. Revisa el texto en **Vista previa** y pulsa **F5**. El pasaje aparecerá en la segunda ventana.
4. Pulsa **F6** para mostrar la bienvenida. Vuelve a pulsarlo para regresar al pasaje.
5. Pulsa **F7** dos veces para probar la pantalla negra y recuperar la imagen. Con **F8** cierras la salida.

Durante el ensayo, los videos comienzan con el volumen a cero. Puedes subirlo desde el reproductor. El ensayo no añade entradas al historial, pero conserva los ajustes que guardes. Para usar el proyector real, cierra el ensayo y abre **Lumen**.

<a id="pantallas"></a>
## 🖥️ Pantallas y bienvenida

1. Conecta el proyector. En Windows pulsa **Win + P** y elige **Extender** para que el público vea únicamente la salida de Lumen.
2. Abre **Configuración → Proyección → Identificar pantallas**. Aparecerá un número en cada pantalla durante unos segundos. Si ya estás proyectando, detén la salida con **F8** antes de identificarlas.
3. Elige el número que apareció en el proyector. Con una sola pantalla, la salida normal ocupará el mismo monitor que la consola.
4. En **Pantalla de bienvenida**, revisa la miniatura. Usa **Cambiar imagen** para elegir el fondo de tu iglesia. **Imagen completa** conserva los bordes y **Llenar pantalla** puede recortarlos.
5. Cuando estés listo, pulsa **Proyectar bienvenida** o **F6**.

> **Antes del culto**, comprueba desde el fondo del templo que el texto se lea bien. Reproduce unos segundos de un himno y verifica que el sonido salga por el equipo de la iglesia.

<a id="biblia"></a>
## 📖 Biblia

Elige una **Traducción** en el panel izquierdo. Lumen incluye **Reina-Valera 1909 (RV1909)** y **Santa Biblia libre Latinoamericano (BLL)**.

| Tarea | Cómo hacerlo |
| --- | --- |
| Buscar una cita | Pulsa **Ctrl + L**, escribe `Salmos 23:1` y selecciona el resultado. |
| Buscar una palabra | Escribe `esperanza` y elige una coincidencia de la lista. |
| Navegar sin escribir | Selecciona el libro, el capítulo y el versículo en ese orden. |
| Leer varios versículos | Selecciona el primero y mantén **Mayús** al hacer clic en el último. Puedes preparar hasta seis versículos consecutivos del mismo capítulo. |
| Comparar traducciones | Pulsa **Comparar** y elige la segunda versión. Los encabezados identifican cada texto. Se proyecta la versión principal. |

**Ejemplo para una lectura responsiva.** En modo **Manual**, selecciona Salmos 23:1 y amplía la selección hasta el versículo 3. Pulsa **Ctrl + Intro**. Repite con los versículos 4 al 6. Tendrás dos lecturas listas en **Programa del culto**.

<a id="importar-biblias"></a>
### Importar otras Biblias

Abre **Configuración → Biblioteca** o pulsa **Importar Biblia** desde la vista Biblia. Usa **Importar Biblias** para seleccionar archivos o **Importar carpeta** para leer una carpeta completa.

| Formato | Qué debes seleccionar |
| --- | --- |
| JSON de Lumen o Scrollmapper | El archivo de la traducción, por ejemplo, `rv1909.json`. |
| XML Zefania | El archivo `.xml` de la Biblia. |
| USFM o SFM | Los libros de una misma versión, por ejemplo, `01-GEN.usfm` y `02-EXO.usfm`. |
| ZIP de USFM | El archivo comprimido que contiene los libros. |

Importa por separado los libros sueltos de distintas traducciones. Lumen agrupa los de un mismo lote como una sola versión. Conserva los originales en su ubicación y comprueba que la nueva edición aparezca en **Traducción**. Consulta las [fuentes y permisos de las Biblias](docs/FUENTES_Y_TRADUCCIONES.md).

<a id="diseno"></a>
## 🎨 Diseño de versículos

Prepara una lectura y pulsa **Ctrl + E** o **Editar**. Arrastra el texto, la cita o la línea sobre la vista previa. Las flechas permiten ajustar la posición con precisión. Las reglas y guías solo aparecen en el editor.

| Pestaña | Qué puedes cambiar |
| --- | --- |
| **Texto** | Fuente de Windows, tamaño, negrita, ancho, interlineado, alineación, justificación, sombra y contorno. Pulsa **RGB** para elegir un color personalizado. |
| **Cita** | Posición y aspecto de la referencia. Puedes mostrar «Juan 3:16», la abreviatura de la traducción o ambas. |
| **Línea** | Visibilidad, tamaño, posición y color del separador. |
| **Fondo** | Color, degradado, imagen o video en bucle sin sonido. Arrastra una zona libre para encuadrar la imagen y ajusta el zoom o el oscurecimiento. |
| **Temas** | Guarda un diseño con nombre, recupéralo o actualízalo para otro culto. |

Si el texto apenas se mueve hacia los lados, reduce el **Ancho** de la caja. Los pasajes largos pueden reducir automáticamente el tamaño de la letra para caber en pantalla.

- **Guardar** conserva el diseño para las próximas proyecciones.
- **Guardar y proyectar** también envía el versículo al público de inmediato.
- **Ctrl + Z** deshace el último cambio. **Cancelar** o **Esc** descarta el borrador. Los temas que ya guardaste se conservan.

<a id="himnario"></a>
## 🎵 Himnario

### Vincular videos

1. Reúne tus videos MKV en una carpeta. Pon el número del himno al principio del nombre, por ejemplo, `001 Cantad alegres al Señor.mkv`.
2. Abre **Configuración → Biblioteca → Carpeta de videos** y selecciona la carpeta principal. Lumen también revisa las subcarpetas.
3. Comprueba cuántos videos quedaron vinculados. En **Himnario**, busca por número o por título.
4. Selecciona **Cantado** para la primera pista o **Instrumental** para la segunda. Comprueba el estado que aparece en pantalla y pulsa **Reproducir** o **F5**.

La pista instrumental depende del contenido del MKV. Si el archivo tiene una sola pista, Lumen no puede separar la voz. Durante la reproducción puedes pulsar sobre la barra de tiempo para avanzar o retroceder y usar **Espacio** para pausar o continuar.

### Revisar los himnos antes del culto

Abre **Revisar himnario** en el menú lateral. La barra indica cuántos himnos se han revisado. Puedes pulsar **Cancelar revisión** y volver a ejecutar **Revisar de nuevo** cuando te convenga.

| Resultado | Qué significa | Qué hacer |
| --- | --- | --- |
| Archivo faltante | Lumen no encuentra un video utilizable para ese número. | Comprueba el nombre y la carpeta o usa **Vincular video** para elegir el MKV correcto. |
| Aviso de duración | Los datos del archivo indican que la pista instrumental termina más de cinco segundos antes que la imagen. | Escucha el final de esa pista antes de usarla. El video sigue disponible. |

<a id="programa"></a>
## 📋 Programa del culto

El **Programa del culto** reúne himnos y lecturas en el orden en que vas a utilizarlos. Para prepararlo sin cambiar lo que ve el público, elige **Manual** en el panel de proyección.

| Momento | Selección de ejemplo | Acción |
| --- | --- | --- |
| Apertura | Himno 001 | Elige el himno y pulsa **Ctrl + Intro**. |
| Lectura bíblica | Juan 3:16–17 | Selecciona ambos versículos y pulsa **Ctrl + Intro**. |
| Predicación | Romanos 8:28 | Busca la cita y pulsa **Ctrl + Intro**. |

También puedes añadir cada selección con el botón **Programa** de la vista previa.

1. Abre **Programa del culto** y usa **Subir** y **Bajar** para cambiar el orden.
2. Pulsa **Guardar programa** antes de cerrar Lumen. Al guardar otra vez se sustituye la copia anterior.
3. El día del culto, espera a que carguen las traducciones y pulsa **Cargar programa**.
4. En cada tarjeta, usa **Preparar** para revisar el contenido en la consola o **Proyectar** para enviarlo directamente a la pantalla.

**Favoritos** sirve para conservar elementos que usas con frecuencia. Por ejemplo, selecciona el himno de apertura y pulsa la estrella o **Ctrl + D**. **Historial** reúne las últimas 50 selecciones distintas. Si quitas un elemento del programa, los favoritos o el historial por error, pulsa **Ctrl + Z** para recuperar la última eliminación.

<a id="en-vivo"></a>
## 🎛️ Controles en vivo

En el panel **Proyección**, pulsa el botón **Manual** o **Automático** para alternar entre los dos modos.

- **Manual** te permite preparar la siguiente lectura mientras la anterior sigue en pantalla. Pulsa **F5** cuando llegue el momento de cambiar. Un doble clic también puede enviar la selección.
- **Automático** envía la selección con un clic. Úsalo cuando quieras pasar directamente de un versículo al siguiente.

**Para dejar la pantalla en negro sin mostrar el escritorio, usa F7.** Pulsa F7 otra vez para volver al contenido. **F8** cierra la salida y puede dejar visible el escritorio de Windows.

<a id="remoto"></a>
## 📱 Control remoto

1. Conecta la computadora y el teléfono a la misma red privada. La computadora también puede estar conectada por cable al mismo router.
2. En Lumen abre **Control remoto → Activar y mostrar código QR**.
3. Escanea el QR con la cámara del teléfono y abre el enlace. El QR incluye el PIN de la sesión. No necesitas instalar otra aplicación.
4. Si prefieres conectarte manualmente, escribe en el navegador la dirección completa que muestra Lumen, incluido `http://` y el puerto. Introduce el PIN de ocho dígitos y pulsa **Vincular teléfono**.

Desde **Biblia**, pulsa **Ver pasaje** para revisar la selección en el teléfono y **Proyectar pasaje** para enviarla. En **Himnario** puedes buscar el canto y elegir la pista. En **Programa** puedes usar la lista preparada en la computadora. Para saltar a un punto del video, pulsa **Cambiar posición**, mueve la barra y confirma con **Ir a esta posición**.

> El mando usa HTTP local sin cifrar. Quien tenga el QR puede controlar la proyección. Evita mostrarlo al público. Usa **Renovar QR y desconectar teléfonos** para cambiar el acceso o **Desactivar control remoto** al terminar.

<a id="atajos"></a>
## ⌨️ Atajos

También puedes consultarlos dentro de **Configuración → Atajos**.

| Tecla | Acción |
| --- | --- |
| **F5** | Proyectar la selección o reproducir el himno. |
| **F6** | Mostrar la bienvenida o volver al contenido. |
| **F7** | Poner la pantalla en negro o recuperar la imagen. |
| **F8** | Cerrar la salida de proyección. |
| **Espacio** | Pausar o reanudar el video. |
| **Ctrl + L** | Ir al buscador. |
| **Mayús + clic** | Ampliar el pasaje hasta el versículo elegido. |
| **Ctrl + E** | Abrir el editor de versículos. |
| **Ctrl + D** | Añadir o quitar un favorito. |
| **Ctrl + Intro** | Añadir la selección al programa. |
| **Ctrl + Z** | Deshacer en el editor o recuperar la última eliminación. |
| **Ctrl y +** / **Ctrl y −** | Aumentar o reducir el tamaño de la interfaz. |
| **Ctrl + 0** | Volver al tamaño Grande. |

<a id="actualizaciones"></a>
## 🔄 Actualizaciones

Lumen consulta la última versión estable en GitHub al abrirse, excepto en modo ensayo o si desactivas la búsqueda en **Configuración → Acerca de**. También puedes pulsar **Buscar ahora** en cualquier momento con conexión a Internet.

Si hay una versión nueva, lee las novedades, guarda el programa y detén la proyección con **F8**. Pulsa **Reiniciar e instalar**. Lumen descarga el instalador, comprueba su tamaño, su suma SHA-256 y su firma, y vuelve a abrir la aplicación instalada.

Para actualizar manualmente, cierra Lumen y ejecuta el MSI de la [última publicación](https://github.com/elorenzog/lumen/releases/latest). Hazlo antes o después del culto para evitar interrupciones.

<a id="datos"></a>
## 💾 Datos y respaldo

Para abrir el perfil habitual, pulsa **Win + R**, pega `%LOCALAPPDATA%\LUMEN-GPUI` y pulsa **Intro**. Si existe una carpeta `.lumen-local` junto al ejecutable, Lumen utiliza ese perfil. La copia del proyecto y la instalada pueden tener datos diferentes.

| Archivo | Contenido |
| --- | --- |
| `consola.json` | Preferencias, diseños, favoritos e historial. |
| `programa.txt` | Último programa guardado. |
| `himnario.txt` | Ruta de la carpeta de videos. |
| `Lumen.log` | Registro de diagnóstico. |

Para cambiar de equipo, guarda el programa, cierra Lumen y copia la carpeta del perfil. Lleva también los videos, las Biblias vinculadas y los fondos originales. Si las rutas cambian, vuelve a seleccionar las carpetas y comprueba el programa en modo ensayo.

<a id="ayuda"></a>
## ❓ Problemas frecuentes

<details>
<summary><strong>El proyector muestra la consola o el escritorio</strong></summary>

Pulsa **Win + P → Extender**. Detén la salida con **F8**, identifica las pantallas en **Configuración → Proyección** y selecciona la del proyector. Pulsa **F6** para comprobar la bienvenida. Si solo tienes un monitor, utiliza **Ensayo de proyección**.

</details>

<details>
<summary><strong>Veo los 613 títulos, pero no puedo reproducir los himnos</strong></summary>

El catálogo está incluido y los videos se vinculan por separado. Prueba con un MKV numerado en **Configuración → Biblioteca → Carpeta de videos**. Si antes funcionaba, comprueba que el disco externo esté conectado y que Windows le haya asignado la misma letra. Después abre **Revisar himnario**.

</details>

<details>
<summary><strong>El video se ve, pero no escucho la música</strong></summary>

Si estás ensayando, sube el volumen de Lumen. Comprueba el silencio del reproductor y la salida de audio de Windows. Al conectar un cable HDMI, el sonido puede salir por el proyector. Prueba también la pista **Cantado**.

</details>

<details>
<summary><strong>Escaneo el QR y el teléfono no abre la página</strong></summary>

Mantén Lumen abierto con el mando activo. Escribe la dirección que aparece en la computadora, con el puerto indicado. El puerto preferido es `8787`, pero puede cambiar. Si tampoco abre, verifica que el teléfono use la red de la iglesia y que esa red permita la comunicación entre equipos. Las redes de invitados pueden aislar los dispositivos.

Si la página abre y solicita el PIN, utiliza el de la sesión actual. Si renovaste el QR, escanea el nuevo.

</details>

<details>
<summary><strong>Una Biblia importada no aparece o falta una lectura del programa</strong></summary>

Comprueba que el archivo original siga en su ubicación y que la traducción figure en **Biblia → Traducción**. Si hace falta, [vuelve a importarla](#importar-biblias). Espera a que termine de cargar antes de pulsar **Cargar programa**.

</details>

<details>
<summary><strong>¿Cómo informo de un problema?</strong></summary>

En **Configuración → Acerca de**, pulsa **Mostrar el registro**. [Abre una incidencia](https://github.com/elorenzog/lumen/issues/new) indicando la versión de Lumen, qué hiciste y qué apareció en pantalla. Revisa las capturas y el registro antes de compartirlos. Oculta el QR, el PIN y las rutas personales.

</details>

<a id="desarrollo"></a>
## 🛠️ Desarrollo, pruebas y publicación

<details>
<summary><strong>Compilar y ejecutar en Windows x64</strong></summary>

La aplicación nativa usa Rust, GPUI y LibVLC 3. El archivo [rust-toolchain.toml](rust-toolchain.toml) fija la versión de Rust. Instala el destino MSVC x64 y las herramientas de compilación de Visual Studio.

- [crates/app](crates/app) contiene las ventanas, el editor, el mando y el actualizador.
- [crates/core](crates/core) contiene el catálogo, la lectura de Biblias y los índices.
- [crates/video](crates/video) controla la reproducción.

Prepara LibVLC de 64 bits en `tools/vlc` o `src-tauri/tools/vlc`, con `libvlc.dll`, `libvlccore.dll`, los complementos y los avisos de licencia. Los filtros y fondos de video necesitan `ffmpeg.exe` y `ffprobe.exe` en la carpeta de herramientas.

```powershell
cargo test --workspace --locked --release
cargo build --locked --release
Copy-Item target\release\lumen-app.exe Lumen.exe
.\Iniciar-LUMEN.cmd
```

En la copia del proyecto, [Simular-pantalla.cmd](Simular-pantalla.cmd) inicia el ensayo y [Iniciar-LUMEN-Remoto.cmd](Iniciar-LUMEN-Remoto.cmd) abre el mando activo. También puedes usar `Lumen.exe --simulate` o `Lumen.exe --remote`.

La [edición Tauri](README-tauri.md) se conserva como referencia histórica.

</details>

<details>
<summary><strong>Formatos locales y pruebas del himnario</strong></summary>

Las traducciones incluidas se leen de `resources`. El JSON de Lumen requiere `abbreviation` y una lista `verses` con `book`, `chapter`, `verse` y `text`. Para enlaces locales del proyecto, conserva las traducciones autorizadas en `Biblias-para-importar`.

`LUMEN_HIMNARIO` tiene prioridad sobre la carpeta guardada. Si faltan ambas, se busca la colección en el proyecto, en la unidad D y en Documentos. Las correcciones de numeración de los himnos 612 y 613 solo se aplican a grabaciones identificadas por SegmentUID. Para la colección original, conserva la copia reparada del 479 en `resources/local-media`.

Con videos disponibles, `cargo run --release --locked -- --smoke` prueba el himno 001 sin volumen, cambia a instrumental y proyecta Juan 3:16. Usa `--smoke 479` para probar otro número. Ejecuta estas pruebas fuera del culto. En la colección original conviene comprobar el final instrumental de los himnos 373, 376, 379, 382, 384, 391, 392, 394, 396 y 400.

</details>

<details>
<summary><strong>Generar un instalador y publicar una actualización</strong></summary>

Usa [scripts/build-gpui-installer.ps1](scripts/build-gpui-installer.ps1) con Node.js, WiX 3, la CLI de Tauri del proyecto y los recursos de distribución en `src-tauri/tools`. Configura la clave correspondiente a la clave pública de Lumen mediante `TAURI_SIGNING_PRIVATE_KEY` o `TAURI_SIGNING_PRIVATE_KEY_PATH` y su contraseña. Mantén la clave privada fuera del repositorio.

Publica el MSI, su firma y la suma de verificación en una versión estable de GitHub con la etiqueta `gpui-vX.Y.Z`. El actualizador comprueba que la firma corresponda al nombre y a la versión del instalador.

- `LUMEN-X.Y.Z-x64.msi`
- `LUMEN-X.Y.Z-x64.msi.sig`
- `LUMEN-SHA256.txt`

Una publicación sin firma solo permite instalación manual.

</details>
