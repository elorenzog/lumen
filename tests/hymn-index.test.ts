import { describe, expect, it } from 'vitest';
import { readFile } from 'node:fs/promises';
import { defaults, hymnSchema, snapshotSchema, welcome } from '../src/shared/contracts';
import type { Hymn } from '../src/shared/contracts';
import { indexRows, searchIndex, selectedIndex } from '../src/shared/hymn-index';

type RawEntry = { id: number; number2009: number; number1962: number | null; titles: string[] };
const bundled: RawEntry[] = JSON.parse(await readFile('resources/hymn-numbering.json', 'utf8')).entries;

const hymn = (id: string, number2009: number, extra: object = {}): Hymn =>
  hymnSchema.parse({
    id,
    number: number2009,
    title: bundled.find(entry => entry.number2009 === number2009)?.titles[0] ?? 'Himno',
    path: 'fixture.mkv',
    duration: 120,
    tracks: [{ index: 1, label: 'Cantado', language: 'spa' }],
    size: 1,
    modified: 0,
    edition: '2009',
    number2009,
    ...extra,
  });

const catalogue = (hymns: Hymn[] = []) =>
  snapshotSchema.parse({
    ...defaults,
    hymns,
    hymnIndex: bundled.map(entry => ({ id: String(entry.id), number2009: entry.number2009, number1962: entry.number1962, titles: entry.titles })),
    bibles: [],
    displays: [],
    output: { slide: welcome, preparing: null, blackout: false, playing: false, position: 0, updatedAt: 0, connected: false, displayId: null, revision: 0 },
  });

describe('Given the bundled hymnal index and no imported files', () => {
  it('lists every title of both editions before any file is imported', () => {
    const rows = indexRows(catalogue());
    expect(rows).toHaveLength(613);
    expect(rows[0]?.number).toBe(1);
    expect(rows[0]?.number1962).toBe(1);
    expect(rows.every(row => row.status === 'missing' && !row.playable)).toBe(true);
    expect(rows.every((row, index) => index === 0 || row.number >= (rows[index - 1]?.number ?? 0))).toBe(true);
  });

  it('marks a title available once its file is imported and links the media', () => {
    const rows = indexRows(catalogue([hymn('unidos', 3)]));
    const row = rows.find(entry => entry.number === 3);
    expect(row?.status).toBe('available');
    expect(row?.playable?.id).toBe('unidos');
  });

  it('finds a title by its old number, so both editions are browsable', () => {
    const snapshot = catalogue();
    const old11 = indexRows(snapshot).find(entry => entry.number1962 === 11);
    expect(old11).toBeDefined();
    // The new number is not 11, so a match can only come from the old numbering.
    expect(old11?.number).not.toBe(11);
    const found = searchIndex(snapshot, { query: '11', scope: 'title', favorites: false });
    expect(found.some(row => row.id === old11?.id)).toBe(true);
  });

  it('resolves a selected index entry to its linked media', () => {
    const snapshot = catalogue([hymn('unidos', 3)]);
    expect(selectedIndex(snapshot, 'index2009:3')?.playable?.id).toBe('unidos');
    expect(selectedIndex(snapshot, 'index2009:4')?.playable).toBeUndefined();
    expect(selectedIndex(snapshot, 'unidos')).toBeUndefined();
  });
});
