import type { Hymn, Snapshot } from '../shared/contracts';
import { normalize } from '../shared/domain';
import type { HymnSearchScope } from '../shared/domain';

export type HymnEditionKey = '1962' | '2009';

export type IndexRow = {
  readonly id: string;
  readonly edition: HymnEditionKey;
  readonly number: number;
  /** The number of this same hymn in the other edition, when it has one. */
  readonly reference: number | null;
  readonly title: string;
  readonly titles: readonly string[];
  readonly media: readonly Hymn[];
  readonly playable: Hymn | undefined;
  readonly status: 'available' | 'review' | 'missing';
  readonly conflict: boolean;
};

type Catalogue = Pick<Snapshot, 'hymns' | 'hymnIndex'>;
type IndexSearch = { readonly query: string; readonly scope: HymnSearchScope; readonly favorites: boolean };

const idFor = (edition: HymnEditionKey, number: number): string =>
  `${edition === '1962' ? 'old1962' : 'index2009'}:${number}`;

function editionNumber(hymn: Hymn, edition: HymnEditionKey): number | null {
  const mapped = edition === '1962' ? hymn.number1962 : hymn.number2009;
  return mapped ?? (hymn.edition === edition ? hymn.number : null);
}

// Both indexes come from the same bundled catalog. The new hymnal decides the
// numbers and the cross-references; the old index is just the subset of that
// catalog that carries a 1962 number.
export function indexRows(snapshot: Catalogue, edition: HymnEditionKey): readonly IndexRow[] {
  const byNumber = new Map<number, Hymn[]>();
  for (const hymn of snapshot.hymns) {
    const number = editionNumber(hymn, edition);
    if (number !== null) byNumber.set(number, [...(byNumber.get(number) ?? []), hymn]);
  }
  const entries = edition === '1962'
    ? snapshot.hymnIndex.filter(entry => entry.number1962 !== null)
    : snapshot.hymnIndex;
  return entries
    .map((entry): IndexRow => {
      const number = edition === '1962' ? (entry.number1962 as number) : entry.number2009;
      const reference = edition === '1962' ? entry.number2009 : entry.number1962;
      const media = byNumber.get(number) ?? [];
      const conflict = media.length > 1 || media.some(hymn => hymn.numberingConflict);
      const playable = conflict ? undefined : media[0];
      const titles = edition === '1962' && entry.titles1962.length ? entry.titles1962 : entry.titles;
      return {
        id: idFor(edition, number),
        edition,
        number,
        reference,
        title: titles[0] ?? '',
        titles,
        media,
        playable,
        conflict,
        status: playable ? 'available' : media.length ? 'review' : 'missing',
      };
    })
    .sort((left, right) => left.number - right.number);
}

export function searchIndex(snapshot: Catalogue, edition: HymnEditionKey, search: IndexSearch): readonly IndexRow[] {
  const terms = normalize(search.query).split(' ').filter(Boolean);
  return indexRows(snapshot, edition).filter(row => {
    if (search.favorites && !row.media.some(hymn => hymn.favorite)) return false;
    const haystack = normalize(`${row.number} ${row.reference ?? ''} ${row.titles.join(' ')}`);
    const titleMatch =
      (search.scope === 'all' || search.scope === 'title') &&
      terms.every(term => haystack.includes(term));
    if (titleMatch) return true;
    return row.media.some(
      hymn =>
        (search.scope === 'all' || search.scope === 'lyrics') &&
        terms.every(term => normalize(hymn.lyrics).includes(term)),
    );
  });
}

export function selectedIndex(snapshot: Catalogue, selection: string | null): IndexRow | undefined {
  if (!selection) return undefined;
  const edition: HymnEditionKey | null = selection.startsWith('old1962:')
    ? '1962'
    : selection.startsWith('index2009:')
      ? '2009'
      : null;
  if (!edition) return undefined;
  return indexRows(snapshot, edition).find(row => row.id === selection);
}

export function referenceRow(snapshot: Catalogue, row: IndexRow): IndexRow | undefined {
  if (row.reference === null) return undefined;
  const edition: HymnEditionKey = row.edition === '1962' ? '2009' : '1962';
  return indexRows(snapshot, edition).find(candidate => candidate.number === row.reference);
}
