import { formatTime } from '../shared/domain';
import { displayHymnNumber, editionNames, searchEditionHymns } from '../shared/hymn-editions';
import { hymnEditionPicker, hymnNumberingDetail, hymnNumberingSummary } from './hymn-editions';
import { button, empty, esc, icon } from './primitives';
import { currentHymn } from './state';
import type { UIState } from './state';
import { hymnEditor } from './hymn-editor';
import { indexRows, referenceRow, searchIndex, selectedIndex } from '../shared/hymn-index';
import type { HymnEditionKey, IndexRow } from '../shared/hymn-index';
import { editionLabel, indexRow, indexStatus } from './hymn-index';

const editionOf = (state: UIState): HymnEditionKey | null =>
  state.hymnEdition === '1962' || state.hymnEdition === '2009' ? state.hymnEdition : null;

export function hymnLibrary(state: UIState): string {
  const edition = editionOf(state);
  const rows = edition ? indexRows(state.snapshot, edition) : [];
  const visible = edition ? searchIndex(state.snapshot, edition, { query: state.query, scope: state.hymnSearchScope, favorites: state.favoriteOnly }) : [];
  const imported = searchEditionHymns(state.snapshot.hymns, { edition: state.hymnEdition, query: state.query, scope: state.hymnSearchScope, favorites: state.favoriteOnly });
  const content = edition
    ? visible.map(row => indexRow(row, state.selectedHymn)).join('')
    : imported.map(hymn => `<button class="hymn-row ${hymn.id === state.selectedHymn ? 'selected' : ''}" data-action="hymn" data-id="${esc(hymn.id)}"><span class="hymn-number">${String(displayHymnNumber(hymn, state.hymnEdition)).padStart(3, '0')}</span><span><strong>${esc(hymn.title)}</strong><small>${hymnNumberingSummary(hymn)}<br>${formatTime(hymn.duration)} · ${hymn.tracks.length} audio(s)${hymn.favorite ? ' · Favorito' : ''}</small></span>${icon('right')}</button>`).join('');
  const heading = edition === '1962' ? 'Catálogo antiguo' : edition === '2009' ? 'Catálogo nuevo' : 'Tus archivos';
  const count = edition ? rows.length : state.snapshot.hymns.length;
  const available = rows.filter(row => row.playable).length;
  const description = edition
    ? `${count} títulos · ${available} disponibles con archivo. Las equivalencias salen del himnario nuevo.`
    : 'Canción y pista, en el mismo lugar.';
  const hasFiles = state.snapshot.hymns.length > 0;
  const libraryBottom = hasFiles ? '' : `<div class="library-bottom">${button('import-folder', 'Importar carpeta', 'folder', 'secondary')}${button('import-hymns', 'Añadir archivos MKV', 'plus', 'ghost')}</div>`;
  return `<div class="library-heading"><span class="overline">HIMNARIO ADVENTISTA</span>${icon('music')}</div><h2 class="library-title">${heading} <span class="count">${count}</span></h2><p class="muted">${description}</p><div class="hymn-filters">${hymnEditionPicker(state)}<label class="field-label" for="hymn-search-scope">Buscar en</label><select id="hymn-search-scope">${[['all', 'Toda la información'], ['title', 'Número y nombre'], ['lyrics', 'Letra'], ['topic', 'Tema'], ['references', 'Referencia bíblica'], ['authors', 'Letra y música · autores']].map(([id, label]) => `<option value="${id}" ${state.hymnSearchScope === id ? 'selected' : ''}>${label}</option>`).join('')}</select>${button('favorite-filter', state.favoriteOnly ? 'Solo favoritos' : 'Ver favoritos', 'star', state.favoriteOnly ? 'secondary toggled' : 'ghost', `aria-pressed="${state.favoriteOnly}"`)}</div><div class="hymn-list">${content || '<p class="muted padded">No hay títulos para mostrar.</p>'}</div>${libraryBottom}`;
}

function indexDetail(state: UIState, row: IndexRow): string {
  const alternatives = row.titles.slice(1);
  const other = referenceRow(state.snapshot, row);
  const reference = other
    ? `En el himnario ${editionLabel(other)} corresponde al número ${String(other.number).padStart(3, '0')}: ${esc(other.title)}.`
    : 'Este himno no tiene equivalencia en el otro himnario.';
  return `<div class="reader-toolbar"><div class="breadcrumb">Himnario ${icon('right')} Himno ${String(row.number).padStart(3, '0')}</div><span class="edition-tag">${editionLabel(row)}</span></div><div class="hymn-detail unavailable-detail"><div class="overline">HIMNARIO ADVENTISTA</div><div class="large-number">${String(row.number).padStart(3, '0')}</div><h1>${esc(row.title)}</h1>${alternatives.length ? `<p class="muted">También conocido como ${esc(alternatives.join(' · '))}.</p>` : ''}<p class="song-availability" role="status">${indexStatus(row)}</p><p class="muted">${reference} El índice viene con LUMEN. Solo falta el archivo de video: impórtalo y quedará vinculado a este número.</p>${row.media.length ? `<section class="catalogue-media-options"><h2>Videos vinculados para revisar</h2>${row.media.map(hymn => button('hymn', `${hymn.number} · ${hymn.title}`, 'music', 'secondary', `data-id="${esc(hymn.id)}"`)).join('')}</section>` : ''}<div class="detail-actions">${button('project', 'Reproducir en pantalla', 'play', 'primary', 'disabled')}${button('add-program', 'Añadir al programa', 'plus', 'secondary', 'disabled')}${button('import-hymns', 'Añadir archivos MKV', 'plus', 'primary')}</div><p class="small-note">Al importar un MKV, LUMEN lo vincula a su número y nombre del índice.</p></div>`;
}

export function hymnDetail(state: UIState): string {
  const hymn = currentHymn(state);
  const indexed = selectedIndex(state.snapshot, state.selectedHymn);
  if (indexed && !hymn) return indexDetail(state, indexed);
  if (!hymn && state.snapshot.hymns.length) return empty('music', 'Elige un himno', '1. Elige Antiguo o Nuevo. 2. Busca el número o el nombre. 3. Elige el himno y pulsa Reproducir en pantalla.', '');
  if (!hymn) return empty('music', 'La alabanza empieza aquí', 'Importa tus himnos MKV. LUMEN reconocerá el número, el nombre y las pistas de audio de cada archivo.', button('import-folder', 'Importar carpeta de himnos', 'folder', 'primary') + '<div class="filename-example">001 Cantad alegres al Señor.mkv</div>');
  return `<div class="reader-toolbar"><div class="breadcrumb">Himnario ${icon('right')} Himno ${displayHymnNumber(hymn, state.hymnEdition)}</div><span class="edition-tag">${esc(state.hymnEdition === '1962' || state.hymnEdition === '2009' ? editionNames[state.hymnEdition] : editionNames[hymn.edition])}</span></div><div class="hymn-detail"><div class="overline">HIMNARIO ADVENTISTA</div><div class="large-number">${String(displayHymnNumber(hymn, state.hymnEdition)).padStart(3, '0')}</div><h1>${esc(hymn.title)}</h1>${hymnNumberingDetail(hymn)}<div class="hymn-meta">${icon('music')}${formatTime(hymn.duration)}<span>·</span>${hymn.tracks.length} pistas de audio</div><div class="library-divider"></div><h2>Elige cómo acompañar la alabanza</h2><p class="muted">Los nombres de las pistas provienen del archivo. Selecciona la versión cantada o instrumental que corresponda.</p><div class="audio-options">${hymn.tracks.map((track, index) => `<label class="audio-option ${track.index === state.track ? 'selected' : ''}"><input type="radio" name="track" value="${track.index}" ${track.index === state.track ? 'checked' : ''}><span class="audio-icon">${icon(index === 0 ? 'music' : 'volume')}</span><span><strong>${esc(track.index === hymn.sungTrack ? 'Cantado' : track.index === hymn.instrumentalTrack ? 'Instrumental' : track.label)}</strong><small>Audio ${index + 1}${track.language !== 'und' ? ` · ${esc(track.language)}` : ''}</small></span>${track.index === state.track ? icon('check') : ''}</label>`).join('')}</div>${hymn.lyrics ? `<section class="hymn-lyrics"><h2>Letra del himno</h2><p>${esc(hymn.lyrics)}</p></section>` : ''}<div class="detail-actions">${button('favorite-hymn', hymn.favorite ? 'Favorito' : 'Marcar favorito', 'star', hymn.favorite ? 'secondary toggled' : 'secondary', `aria-pressed="${hymn.favorite}"`)}${button('project', 'Reproducir en pantalla', 'play', 'primary', state.busy ? 'disabled' : '')}${button('add-program', 'Añadir al programa', 'plus', 'secondary')}</div><p class="small-note">Puedes elegir el siguiente himno mientras suena el actual. «Detener» cierra la reproducción; «Pausar» conserva la posición.</p>${hymnEditor(hymn, state)}<details><summary>Archivo de origen</summary><p class="file-path">${esc(hymn.path)}</p>${button('remove-hymn', 'Quitar de la biblioteca', 'trash', 'ghost')}</details></div>`;
}
