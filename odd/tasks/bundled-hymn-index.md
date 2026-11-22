# Bundled hymn index, LibVLC playback and Bible layout

Branch: `codex/hymn-projection-latency` (the current working branch). Delivery: local build only; no install, publish, or profile change.
Verification: Windows native unit tests, frontend tests, and the Lumen hymn projection flow in an isolated profile.

## Specs
- S1 — "El indice del himnario adventista nuevo y antiguo debe estar en la app por defecto": the new and old Adventist hymnal index must be browsable in the app without importing any file. The videos are not shipped; only the index.
- S2 — "solo se hara una importacion": the import button stays visible until hymns are imported, and then it no longer makes sense to keep it there.
- S3 — "con la biblia ese boton que esta en el indice es mejor que este solamente en la configuracion": the Bible import button belongs only in Settings, not in the Bible index.
- S4 — "que se use libVLC ya definitivamente pero que se mantenga los efectos y demas": LibVLC is the playback engine, and the fade to transparency, the quick fade-in, the blackout and the rest of the effects are kept.
- S5 — "quiero que cuando acabe el himno se quite de una vez la proyeccion": when the hymn ends, the projection is removed at once.
- S6 — "que el fondo de la biblia se pueda personalizar mas": the Bible background must be customizable in full, so the biblical text, the reference and the rest can be placed wherever the user wants. The Bible background is a different thing from the base screen: the base screen is what is shown with no content, and the Bible background is what carries the projected verse.

## Tasks
- T1 (S1, done): Ship the hymn index by default. `resources/hymn-numbering.json` (613 entries) is the only bundled catalog. The new index lists all 613 entries and the old index derives from the 367 entries that carry a 1962 number; both are browsable before import, with entries without a file marked unavailable.
- T2 (S2, done): Hide the hymn import buttons once the library has hymns, and bring them back when the library is empty — in both the Himnario view and the Settings library tab.
- T3 (S3, done): The Bible index no longer carries the import button; "Importar Biblia" and "Importar carpeta de Biblias" live only in Settings → Biblioteca.
- T4 (S4, done): LibVLC is the MKV route in debug and release. The helper is bundled in `tools/` and the runtime is resolved from `LUMEN_LIBVLC`, the bundled `tools/vlc/`, or the installed VLC; the fade, fade-in, blackout and preview are preserved.
- T5 (S5, done): On `End::Finished` the core clears the output, the helper pumps its fade-out message loop and leaves nothing on screen.
- T6 (S6, done): The Bible background now places text, reference and rule independently, with their own alignment, width, size and visibility; the base screen keeps its own separate configuration.

## Log
- L1: The user asked for the new and old Adventist hymnal index to ship by default without the videos, so that only an import is left to do. The import button stays until hymns are imported and then goes away. The Bible import button belongs only in Settings. LibVLC becomes the engine for good, keeping the effects. The projection is removed as soon as the hymn ends. The Bible background becomes fully customizable, with the verse text, the reference and the rest placed wherever wanted. The Bible background is a different thing from the base screen.
- L2: The catalogue data is already bundled: `resources/hymn-numbering.json` holds 613 entries with the 2009 number, the 1962 number and the titles, and `resources/hymnal-1962.json` holds the 527 titles of the old hymnal. The work is to present them as an index that is browsable before any file is imported.
- L3: Implemented all six tasks. The native route no longer depends on `cfg!(debug_assertions)`; the helper and runtime are located at start, so a release build uses LibVLC when its runtime is available and keeps the MP4 preparation as fallback.
- L4: Verification observed: `cargo check` and `cargo build --features custom-protocol` pass; 78 Rust tests pass including the new bundled-index and Bible-placement validation tests; 82 frontend tests pass including the index rows, projection placement, import visibility and import location; `npx tsc --noEmit` is clean; `node scripts/e2e-tauri.mjs` passes with no LibVLC environment variables, confirming helper and runtime auto-discovery.
- L5: El usuario eligió incluir el runtime de LibVLC en el instalador. Se agregó `scripts/bundle-libvlc.mjs`, invocado desde `scripts/prepare-tauri.mjs`, que copia `libvlc.dll`, `libvlccore.dll`, el árbol de `plugins` y los avisos de licencia a `src-tauri/tools/vlc/`; `tauri.conf.json` ya incluye `tools/` en el paquete.
- L6: El primer E2E con el runtime empaquetado falló porque el escaneo inicial de plugins superaba la espera de 2 segundos del helper. Se amplió a 10 segundos y se bombean mensajes durante la espera, para que la salida de vídeo pueda iniciarse. El E2E vuelve a pasar con el runtime empaquetado y sin variables de entorno.
- L7: Siguiente paso: confirmar la compilación completa y hacer los commits de las unidades de trabajo en la rama actual.
- L8: El usuario pidió rehacer el enfoque: `hymnal-1962.json` (catálogo externo de 527 títulos) se eliminó, junto con `oldHymnCatalog`, `OldHymnCatalogEntry`, `read_old_catalog` y los módulos `old-hymn-catalog`. Ahora `hymn-numbering.json` es la única fuente: el índice nuevo lista 613 entradas y el antiguo las 367 con número 1962, con referencias cruzadas entre ambos. El control remoto y el editor usan el mismo catálogo.
- L9: La regla de anotación quedó única: edición + número identifican una entrada; el título solo desempata cuando un número aparece en dos entradas. Se eliminó el tratamiento especial para archivos sin edición y la comparación con títulos externos.
