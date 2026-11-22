import type { IndexRow } from '../shared/hymn-index';
import { esc, icon } from './primitives';
import { formatTime } from '../shared/domain';

export const indexStatus = (row: IndexRow): string =>
  row.status === 'available'
    ? 'Disponible'
    : row.status === 'review'
      ? 'Equivalencia por revisar'
      : 'Canción no disponible';

export function indexRow(row: IndexRow, selection: string | null): string {
  const selected = row.id === selection || row.media.some(hymn => hymn.id === selection);
  const title = row.titles[0] ?? '';
  const alternatives = row.titles.slice(1);
  return `<button type="button" class="hymn-row catalogue-row ${selected ? 'selected' : ''} ${row.status === 'available' ? '' : 'song-unavailable'}" data-action="hymn" data-id="${row.id}" data-availability="${row.status}" ${row.playable ? `data-media-id="${esc(row.playable.id)}"` : ''}><span class="hymn-number">${String(row.number).padStart(3, '0')}</span><span><strong>${esc(title)}</strong><small>${indexStatus(row)}${row.number1962 !== null ? ` · Antiguo ${String(row.number1962).padStart(3, '0')}` : ''}${row.playable ? ` · ${formatTime(row.playable.duration)}` : ''}${alternatives.length ? `<br>También: ${esc(alternatives.join(' · '))}` : ''}</small></span>${icon('right')}</button>`;
}
