import type { IndexRow } from '../shared/hymn-index';
import { esc, icon } from './primitives';
import { formatTime } from '../shared/domain';

export const indexStatus = (row: IndexRow): string =>
  row.status === 'available'
    ? 'Disponible'
    : row.status === 'review'
      ? 'Equivalencia por revisar'
      : 'Canción no disponible';

export const editionLabel = (row: IndexRow): string =>
  row.edition === '1962' ? 'Antiguo (1962)' : 'Nuevo (2009)';

const shortEdition = (row: IndexRow): string =>
  row.edition === '1962' ? 'Nuevo' : 'Antiguo';

export function indexRow(row: IndexRow, selection: string | null): string {
  const selected = row.id === selection || row.media.some(hymn => hymn.id === selection);
  const alternatives = row.titles.slice(1);
  const reference = row.reference === null ? '' : ` · ${shortEdition(row)} ${String(row.reference).padStart(3, '0')}`;
  return `<button type="button" class="hymn-row catalogue-row ${selected ? 'selected' : ''} ${row.status === 'available' ? '' : 'song-unavailable'}" data-action="hymn" data-id="${row.id}" data-availability="${row.status}" ${row.playable ? `data-media-id="${esc(row.playable.id)}"` : ''}><span class="hymn-number">${String(row.number).padStart(3, '0')}</span><span><strong>${esc(row.title)}</strong><small>${indexStatus(row)}${reference}${row.playable ? ` · ${formatTime(row.playable.duration)}` : ''}${alternatives.length ? `<br>También: ${esc(alternatives.join(' · '))}` : ''}</small></span>${icon('right')}</button>`;
}
