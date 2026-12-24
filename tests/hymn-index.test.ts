import { describe, expect, it } from 'vitest';
import { readFile } from 'node:fs/promises';
import { defaults, hymnSchema, snapshotSchema, welcome } from '../src/shared/contracts';
import type { Hymn } from '../src/shared/contracts';
import { indexRows, referenceRow, searchIndex, selectedIndex } from '../src/shared/hymn-index';

type RawEntry = { id: number; number2009: number; number1962: number | null; titles: string[]; titles1962: string[] };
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
    hymnIndex: bundled.map(entry => ({ id: String(entry.id), number2009: entry.number2009, number1962: entry.number1962, titles: entry.titles, titles1962: entry.titles1962 })),
    bibles: [],
    displays: [],
    output: { slide: welcome, preparing: null, blackout: false, playing: false, position: 0, updatedAt: 0, connected: false, displayId: null, revision: 0 },
  });

describe('Given the bundled hymnal index as the only source of truth', () => {
  it('builds both indexes from the same catalog before any file is imported', () => {
    const snapshot = catalogue();
    const current = indexRows(snapshot, '2009');
    const old = indexRows(snapshot, '1962');
    expect(current).toHaveLength(613);
    expect(old).toHaveLength(bundled.filter(entry => entry.number1962 !== null).length);
    expect(old.every(row => row.reference !== null && row.status === 'missing')).toBe(true);
    expect(current.every((row, index) => index === 0 || row.number >= (current[index - 1]?.number ?? 0))).toBe(true);
  });

  it('keeps the cross-reference between both editions', () => {
    const snapshot = catalogue();
    const old = indexRows(snapshot, '1962').find(row => row.number === 3);
    const current = old ? referenceRow(snapshot, old) : undefined;
    expect(old?.title).toBe('¡Santo! ¡Santo! ¡Santo!');
    expect(old?.reference).toBe(60);
    expect(current?.number).toBe(60);
    expect(current?.reference).toBe(3);
    expect(referenceRow(snapshot, current!)).toEqual(old);
  });

  it('marks a title available once its file is imported', () => {
    const withFile = catalogue([hymn('unidos', 3, { number1962: 11 })]);
    const rows = indexRows(withFile, '2009');
    const row = rows.find(entry => entry.number === 3);
    expect(row?.status).toBe('available');
    expect(row?.playable?.id).toBe('unidos');
    const old = referenceRow(withFile, row!);
    expect(old?.playable?.id).toBe('unidos');
  });

  it('selects and searches rows in either edition', () => {
    const snapshot = catalogue();
    expect(selectedIndex(snapshot, 'index2009:60')?.number).toBe(60);
    expect(selectedIndex(snapshot, 'old1962:3')?.number).toBe(3);
    expect(selectedIndex(snapshot, 'unidos')).toBeUndefined();
    const found = searchIndex(snapshot, '1962', { query: '3', scope: 'title', favorites: false });
    expect(found.some(row => row.id === 'old1962:3')).toBe(true);
  });
});
