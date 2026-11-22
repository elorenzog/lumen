import { describe, expect, it, vi } from 'vitest';
import { readFile } from 'node:fs/promises';
import { defaults, hymnSchema, snapshotSchema, welcome } from '../src/shared/contracts';
import type { Bible, Hymn } from '../src/shared/contracts';
import type { UIState } from '../src/ui/state';
import { hymnDetail, hymnLibrary } from '../src/ui/hymnal';
import { bibleLibrary } from '../src/ui/bible';
import { settingsPage } from '../src/ui/settings';
import { currentHymn, selectionSlide } from '../src/ui/state';
import { indexRows } from '../src/shared/hymn-index';
import { inspector } from '../src/ui/inspector';

vi.mock('lucide', async importOriginal => ({ ...await importOriginal<typeof import('lucide')>(), createElement: () => ({ outerHTML: '<svg></svg>' }) }));
const hymn = (id: string, number: number, extra: object = {}): Hymn => hymnSchema.parse({ id, number, title: 'Unidos en espíritu', path: 'fixture.mkv', duration: 120, tracks: [{ index: 1, label: 'Cantado', language: 'spa' }], size: 1, modified: 0, edition: '2009', number1962: 11, number2009: number, ...extra });
const rows = JSON.parse(await readFile('resources/hymn-numbering.json', 'utf8')).entries;
const catalog = rows.map((entry: { id: number; number2009: number; number1962: number | null; titles: string[]; titles1962: string[] }) => ({ id: String(entry.id), number2009: entry.number2009, number1962: entry.number1962, titles: entry.titles, titles1962: entry.titles1962 }));
const oldCount = rows.filter((entry: { number1962: number | null }) => entry.number1962 !== null).length;

function fixture(): UIState {
  const hymns = [hymn('unidos', 3), hymn('nuevo', 11, { title: 'Alma bendice al Señor', number1962: null }), hymn('sin-edicion', 7, { title: 'Archivo propio', edition: 'unknown', number1962: null, number2009: null })];
  const bible: Bible = { id: 'test', name: 'Prueba', abbreviation: 'PR', source: '', license: '', verses: [] };
  const snapshot = snapshotSchema.parse({ ...defaults, hymns, hymnIndex: catalog, bibles: [], displays: [], output: { slide: welcome, preparing: null, blackout: false, playing: false, position: 0, updatedAt: 0, connected: false, displayId: null, revision: 0 } });
  return { appearanceDraft: null, appearanceBusy: false, presetName: '', presetId: '', appearanceMessage: '', rangeInput: '', snapshot, bible, view: 'himnario', book: 43, chapter: 3, selected: [], selectedHymn: 'unidos', track: 1, query: '', bookQuery: '', testament: 'all', busy: false, message: '', displayId: 1, comparison: null, comparisonId: '', catalog: [], catalogLoaded: false, searchResults: null, bookLayout: 'grid', hymnEdition: 'all', favoriteOnly: false, hymnSearchScope: 'all', hymnDraft: null };
}

describe('Given one catalog that drives both hymnal indexes', () => {
  it('offers both editions with their sizes', () => {
    const html = hymnLibrary(fixture());
    expect(html).toContain('Antiguo'); expect(html).toContain(`${oldCount} títulos`);
    expect(html).toContain('Nuevo'); expect(html).toContain('613 títulos');
  });
  it('builds the old index from the new catalog, with its cross-references', () => {
    const state = fixture(); state.hymnEdition = '1962'; state.snapshot.hymns = [];
    const html = hymnLibrary(state);
    expect(html).toContain('Catálogo antiguo');
    expect(html.match(/class="hymn-row/g)).toHaveLength(oldCount);
    expect(html).toContain('Nuevo 060');
  });
  it('builds the new index before any file is imported', () => {
    const state = fixture(); state.hymnEdition = '2009'; state.snapshot.hymns = [];
    const html = hymnLibrary(state);
    expect(html).toContain('Catálogo nuevo');
    expect(html.match(/class="hymn-row/g)).toHaveLength(613);
    expect(html).toContain('Antiguo 001');
  });
  it('shows the counterpart of an index entry in the detail', () => {
    const state = fixture(); state.hymnEdition = '2009'; state.selectedHymn = 'index2009:60'; state.snapshot.hymns = [];
    const html = hymnDetail(state);
    expect(html).toContain('Antiguo (1962) corresponde al número 003');
    expect(html).toMatch(/data-action="project" disabled/);
  });
  it('shows both numbers of an imported hymn without changing its file number', () => {
    const state = fixture(); state.hymnEdition = '1962';
    const html = hymnDetail(state);
    expect(html).toContain('data-numbering="1962"'); expect(html).toContain('data-numbering="2009"');
    expect(html).toContain('>011<'); expect(html).toContain('>003<');
    expect(state.snapshot.hymns[0]?.number).toBe(3);
  });
  it('marks a hymn with no counterpart in the catalog', () => {
    const state = fixture(); state.selectedHymn = 'nuevo';
    expect(hymnDetail(state)).toContain('Sin equivalencia disponible');
  });
  it('resolves a catalog row to its linked media', () => {
    const state = fixture(); state.hymnEdition = '1962'; state.selectedHymn = 'old1962:11';
    expect(currentHymn(state)?.id).toBe('unidos');
    expect(selectionSlide(state)).toMatchObject({ kind: 'hymn', hymnId: 'unidos' });
  });
  it('shows an old index row with no file as unavailable', () => {
    const state = fixture(); state.hymnEdition = '1962'; state.selectedHymn = 'old1962:1';
    expect(inspector(state)).toContain('Canción no disponible');
    expect(inspector(state)).toMatch(/data-action="project" disabled/);
  });
  it('keeps both files assigned to a shared old number visible for review', () => {
    const state = fixture(); state.hymnEdition = '1962';
    state.snapshot.hymns = [hymn('first190', 193, { number1962: 190, numberingConflict: true }), hymn('second190', 293, { number1962: 190, numberingConflict: true })];
    state.selectedHymn = 'first190';
    expect(indexRows(state.snapshot, '1962').filter(row => row.number === 190)[0]?.status).toBe('review');
    expect(hymnDetail(state)).toContain('Equivalencia por revisar');
  });
  it('hides the import buttons once hymns have been imported', () => {
    const html = hymnLibrary(fixture());
    expect(html).not.toContain('data-action="import-folder"');
  });
  it('keeps the Bible import only in Settings', () => {
    const state = fixture();
    expect(bibleLibrary(state)).not.toContain('data-action="import-bible"');
    state.settingsTab = 'biblioteca';
    expect(settingsPage(state)).toContain('data-action="import-bible"');
  });
});
