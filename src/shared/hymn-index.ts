import type { Hymn, Snapshot } from '../shared/contracts';
import { normalize } from '../shared/domain';
import type { HymnSearchScope } from '../shared/domain';

export type IndexRow = {
  readonly id: string;
  readonly number: number;
  readonly titles: readonly string[];
  readonly number1962: number | null;
  readonly media: readonly Hymn[];
  readonly playable: Hymn | undefined;
  readonly status: 'available' | 'missing' | 'review';
  readonly conflict: boolean;
};

type Catalogue = Pick<Snapshot, 'hymns' | 'hymnIndex'>;

const titleKey = (title: string): string =>
  normalize(title)
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .trim();

// The bundled index is browsable before any file is imported: every title is
// listed and the ones without a file are marked as missing.
export function indexRows(snapshot: Catalogue): readonly IndexRow[] {
  const byNumber = new Map<number, Hymn[]>();
  for (const hymn of snapshot.hymns) {
    const number = hymn.number2009 ?? (hymn.edition === '2009' ? hymn.number : null);
    if (number !== null) byNumber.set(number, [...(byNumber.get(number) ?? []), hymn]);
  }
  return snapshot.hymnIndex.map(entry => {
    const media = byNumber.get(entry.number2009) ?? [];
    const conflict = media.length > 1 || media.some(hymn => hymn.numberingConflict);
    const matching = media.filter(hymn =>
      entry.titles.some(title => titleKey(title) === titleKey(hymn.title)),
    );
    const playable = conflict ? (matching.length === 1 ? matching[0] : undefined) : media[0];
    return {
      id: `index2009:${entry.number2009}`,
      number: entry.number2009,
      titles: entry.titles,
      number1962: entry.number1962,
      media,
      playable,
      conflict,
      status: playable ? 'available' : media.length ? 'review' : 'missing',
    };
  });
}

type IndexSearch = {
  readonly query: string;
  readonly scope: HymnSearchScope;
  readonly favorites: boolean;
};

export function searchIndex(
  snapshot: Catalogue,
  search: IndexSearch,
): readonly IndexRow[] {
  const terms = normalize(search.query).split(' ').filter(Boolean);
  return indexRows(snapshot).filter(row => {
    if (search.favorites && !row.media.some(hymn => hymn.favorite)) return false;
    const haystack = normalize(
      `${row.number} ${row.number1962 ?? ''} ${row.titles.join(' ')}`,
    );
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

export function selectedIndex(
  snapshot: Catalogue,
  selection: string | null,
): IndexRow | undefined {
  if (!selection?.startsWith('index2009:')) return undefined;
  return indexRows(snapshot).find(row => row.id === selection);
}
