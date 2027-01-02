<p align="center">
  <img src="docs/assets/github-banner.png" alt="Lumen — Biblia e Himnario Adventista para proyectar en el culto. Vista de Génesis 1 en Windows x64." width="100%" />
</p>

Versión nativa para Windows x64 en Rust 1.100.1 y GPUI 0.3.0. Usa el Himnario Adventista de 2009, con 613 títulos. La interfaz y la proyección se dibujan con GPUI. El video se reproduce con LibVLC 3 sin conversión ni WebView.

## Windows x64 · 1.0.3

La edición del proyecto se inicia con Iniciar-LUMEN.cmd. El instalador MSI instala la aplicación para el usuario actual y añade los accesos Lumen y Ensayo de proyección al menú Inicio. Antes de actualizar cierra la aplicación. Ejecuta el nuevo MSI para reemplazar los archivos del programa. Los perfiles de la copia de trabajo y de la edición instalada son independientes.

El paquete incluye RV1909 y BLL. Para usar otras ediciones en la instalación, abre Ajustes → Biblioteca local → Importar carpeta y selecciona Biblias-para-importar. Se enlazan los JSON locales y se convierte XML Zefania, JSON Scrollmapper, USFM/SFM y ZIP USFM en el perfil local. Los libros USFM sueltos de un lote se consideran parte de la misma versión. Si falta el 479 se busca también la reparación junto a la carpeta del proyecto. Los videos y traducciones personales se mantienen fuera del instalador.

En Himnario → Revisar colección puedes identificar videos ausentes y pistas instrumentales cortas. Vincular MKV cambia el archivo de la selección y conserva el original. Pegar título permite usar el texto que hayas copiado. En Ajustes puedes cambiar el tema y el tamaño de la consola sin alterar la proyección. En **Configuración → Acerca de** puedes consultar la versión, las actualizaciones, el registro y los créditos.

## Actualizaciones desde GitHub

Lumen consulta la última publicación estable de `elorenzog/lumen` una vez al abrirse, salvo en ensayos o si desactivas la búsqueda. **Buscar ahora** funciona también con la opción desactivada. Si hay una versión nueva, consulta las novedades, guarda tu programa y termina la proyección antes de pulsar **Reiniciar e instalar**. La descarga solo empieza al pulsar el botón.

Lumen comprueba de nuevo la publicación, el tamaño, el SHA-256 y la firma del MSI. Windows instala la actualización y abre la versión instalada. Si usas una copia del proyecto, esta conserva su propio perfil y su ejecutable. Los MSI sin firma solo permiten instalación manual.

Para publicar una actualización, usa `scripts/build-gpui-installer.ps1` con la CLI de Tauri del proyecto y la clave privada correspondiente a la clave pública de Lumen configurada mediante `TAURI_SIGNING_PRIVATE_KEY` o `TAURI_SIGNING_PRIVATE_KEY_PATH` y su contraseña. Publica juntos `LUMEN-X.Y.Z-x64.msi` y `LUMEN-X.Y.Z-x64.msi.sig` bajo la etiqueta `gpui-vX.Y.Z`. La firma identifica el nombre y la versión del MSI. Nunca publiques la clave privada.

## Preparar el culto

Para abrir la consola directamente en **Remoto** con el mando activo, ejecuta **Iniciar-LUMEN-Remoto.cmd**. Mantén esa ventana abierta mientras uses el teléfono. El puerto preferido es 8787. Si está ocupado, utiliza la dirección que muestra la consola. Cada sesión genera un PIN nuevo.

Si la cámara no abre el enlace, escribe la dirección completa con `http://` en el navegador del teléfono. Si la consola sigue esperando que el teléfono abra la página, comprueba que ambos dispositivos estén en la misma red y que esta permita la comunicación entre ellos. Si la consola registra una visita pero no se vincula, usa el PIN de la sesión actual.

1. Abre **Iniciar-LUMEN.cmd** o **Lumen.exe** en la carpeta del proyecto. Conserva junto al ejecutable las carpetas de recursos y de reproducción.
2. En **Biblia**, escribe una referencia como `Juan 3:16`, una palabra o un número de versículo del capítulo actual. Intro selecciona la primera coincidencia. Cambia la versión en la barra lateral. Puedes ampliar el pasaje hasta seis versículos del mismo capítulo.
3. En **Himnario Adventista**, escribe el número o el título. **Elegir carpeta** busca archivos MKV en la carpeta y sus subcarpetas. Usa nombres como `001 Cantad alegres al Señor.mkv`. En la colección local, la primera pista es cantada y la segunda instrumental.
4. El botón **+** junto a **Vista previa** agrega la selección. En **Programa**, el disquete guarda la lista y la carpeta recupera la copia guardada. Espera a que se carguen las traducciones que empleaste.
5. Elige la pantalla antes de proyectar. La salida ocupa toda la pantalla designada, incluso cuando solo hay un monitor. Si la proyección tiene el foco, pulsa Esc o F8 para cerrarla o la barra espaciadora para pausar y reanudar el video. Para ensayar en una ventana usa **Simular-pantalla.cmd**. Intro sin búsqueda, doble clic o **Proyectar** envían la selección. El modo automático envía cada selección de la lista. Esc limpia la búsqueda o detiene la proyección.

## Ensayo con una sola pantalla

Abre **Simular-pantalla.cmd** o ejecuta **Lumen.exe --simulate**. La consola y la salida 16:9 se abren en ventanas independientes. Al iniciar se muestra Juan 3:16 y los videos arrancan con el volumen de LUMEN a cero. Puedes subirlo en el reproductor. F5 envía la selección, F6 alterna la bienvenida, F7 alterna el negro y F8 detiene la salida. El ensayo no añade entradas al historial. Los ajustes que guardes sí se conservan. Abre **Iniciar-LUMEN.cmd** para volver a la detección normal de monitores.

## Consola de proyección

- **Comparar** abre una traducción paralela. La proyección usa la principal. Pulsa Mayús y haz clic en el último versículo para ampliar el pasaje. **Importar Biblia** vincula uno o más archivos JSON. Conserva los originales en su ubicación.
- **Ajustes** permite cambiar el fondo, cargar una imagen local, ajustar la fuente y ocultar la referencia. F5 envía la selección. F6 muestra la bienvenida y F7 deja la pantalla en negro. Repite la tecla para recuperar la salida anterior. F8 cierra la proyección.
- **Ctrl + D** marca o desmarca un favorito. El historial conserva las últimas 50 selecciones distintas. **Ctrl + Intro** añade la selección al programa. Usa las flechas del programa para ordenar sus elementos antes de guardar.
- En **Remoto**, pulsa **Activar y mostrar código QR**. Con el teléfono en el mismo Wi-Fi privado, escanea el código para vincularte automáticamente. El QR contiene el PIN de la sesión. Si abres la dirección manualmente, introduce el PIN de ocho dígitos. En **Biblia** elige una traducción, busca palabras o prepara hasta seis versículos consecutivos con **Ver pasaje**. Solo **Proyectar pasaje** cambia la pantalla desde esa vista previa. En **Himnario** busca por título o número y selecciona la pista. En **Programa** puedes proyectar la lista preparada en la PC. Para mover la reproducción, pulsa **Cambiar posición** y confirma con **Ir a esta posición**. La conexión es HTTP local sin cifrar. Al desconectar se invalida el PIN. La red debe permitir conexiones entre los dispositivos.
- Si Windows impide crear el perfil local, LUMEN utiliza la carpeta privada de trabajo `.lumen-local` junto al ejecutable. Si existe, la reutiliza en el siguiente inicio.

## Diseño de versículos

Usa la paleta junto a **Vista previa**, pulsa **Ctrl + E** o entra en **Ajustes**. Arrastra el texto, la cita o el separador directamente. Para encuadrar la imagen, arrastra el fondo en un área libre. Las reglas se pueden ocultar y solo aparecen en el editor. Las flechas lo desplazan un punto porcentual. Para mover el texto más hacia los lados, reduce el ancho de la caja. El tamaño se reduce automáticamente cuando el pasaje necesita más espacio.

- **Versículo** controla la posición, la fuente, la negrita, la alineación, el tamaño, el ancho, el interlineado, el color, la sombra y el contorno.
- **Cita** y **Línea** tienen posición, color, tamaño y visibilidad independientes. Puedes mostrar solo la referencia, solo la traducción o ambas.
- **Fondo** admite colores, degradados, imágenes y videos locales en bucle sin sonido. Ajusta el encuadre, zoom, oscurecimiento y filtros. Los filtros se procesan al soltar el deslizador. Mantén los archivos originales en su ubicación. Los filtros y el video necesitan ffmpeg.exe y ffprobe.exe en la carpeta de herramientas.
- **Mis temas** permite guardar copias con nombre, recuperarlas y actualizarlas. Los temas guardados permanecen al cancelar el borrador.
- **Guardar** aplica el diseño a las próximas proyecciones. **Guardar y proyectar** envía el versículo de la vista previa inmediatamente. **Esc** descarta los cambios pendientes.

## Datos locales

- Las Biblias RV1909 y BLL se leen de `resources`. Añade traducciones autorizadas en JSON LUMEN a `Biblias-para-importar` y vuelve a abrir la aplicación. Se requieren `abbreviation` y una lista `verses` con `book`, `chapter`, `verse` y `text`. Las fuentes, atribuciones y licencias están en los JSON y en [Fuentes y traducciones](docs/FUENTES_Y_TRADUCCIONES.md).
- La variable `LUMEN_HIMNARIO` tiene prioridad sobre la carpeta guardada. Si faltan ambas se busca en la carpeta Himnario del proyecto, en D y en Documentos. Los originales no se modifican. Se identifican por SegmentUID las grabaciones verificadas que llevan un número de archivo erróneo.
- El programa y la ruta de videos se guardan en `%LOCALAPPDATA%\LUMEN-GPUI`. Se conserva el perfil de la edición anterior.

## Desarrollo

El workspace contiene `crates/core` para catálogo, lectura e índices, `crates/video` para el reproductor y `crates/app` para las ventanas y los controles. Se necesita Rust con el destino MSVC x64 y las herramientas de compilación de Visual Studio. El archivo `rust-toolchain.toml` fija la versión del proyecto.

```powershell
cargo test --workspace --locked --release
cargo build --locked --release
Copy-Item target\release\lumen-app.exe Lumen.exe
```

Prepara LibVLC de 64 bits en `tools/vlc` con libvlc.dll, libvlccore.dll, plugins y avisos de licencia. También se admite el runtime ya preparado en `src-tauri/tools/vlc`. Para una prueba local con los videos disponibles, ejecuta `cargo run --release --locked -- --smoke`. Se abre el himno 001 a volumen cero, se cambia a instrumental y se proyecta Juan 3:16. Cierra la aplicación después de la prueba.

## Comprobaciones del himnario

La opción `--smoke 479` permite probar un himno específico sin activar el sonido. La carpeta local `resources/local-media` contiene la copia reparada de la grabación 479. Para utilizarla con la colección original al mover el proyecto, conserva esa carpeta. Si LUMEN encuentra la copia dañada y no encuentra la reparada, la marca como no disponible. Las correcciones de numeración de 612 y 613 solo se aplican a los archivos identificados.

En archivos MKV de esta colección con las tres etiquetas de duración, la vista previa avisa si la pista instrumental termina más de cinco segundos antes que la imagen. El aviso se calcula en segundo plano. Comprueba las pistas 373, 376, 379, 382, 384, 391, 392, 394, 396 y 400 antes de usarlas en un culto.

La [edición Tauri](README-tauri.md) se conserva como referencia de la versión anterior.
