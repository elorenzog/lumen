import { describe, expect, it, vi } from 'vitest';
import { defaults, snapshotSchema, welcome } from '../src/shared/contracts';
import type { UIState } from '../src/ui/state';
import { appearanceEditor } from '../src/ui/appearance-editor';

vi.mock('lucide', async importOriginal => ({ ...await importOriginal<typeof import('lucide')>(), createElement: () => ({ outerHTML: '<svg></svg>' }) }));

const state = (): UIState => ({
  appearanceDraft: { appearance: structuredClone(defaults.settings.appearance), fontSize: defaults.settings.fontSize, theme: 'noche' },
  appearanceBusy: false, presetName: '', presetId: '', appearanceMessage: '', rangeInput: '',
  snapshot: snapshotSchema.parse({ ...defaults, bibles: [], displays: [], output: { slide: welcome, preparing: null, blackout: false, playing: false, position: 0, updatedAt: 0, connected: false, displayId: null, revision: 0 } }),
  bible: { id: 'test', name: 'Prueba', abbreviation: 'PR', source: '', license: '', verses: [] },
  view: 'ajustes', book: 43, chapter: 3, selected: [], selectedHymn: null, track: 0, query: '', bookQuery: '', testament: 'all',
  busy: false, message: '', displayId: 1, comparison: null, comparisonId: '', catalog: [], catalogLoaded: false, searchResults: null,
  bookLayout: 'grid', hymnEdition: 'all', favoriteOnly: false, hymnSearchScope: 'all', hymnDraft: null,
});

describe('Given the appearance editor', () => {
  it('opens on the Bible background and keeps the preview beside the controls', () => {
    const html = appearanceEditor(state());
    const bible = html.indexOf('<legend>Fondo de la Biblia</legend>');
    const fondo = html.indexOf('<legend>Fondo</legend>');
    expect(bible).toBeGreaterThan(-1);
    expect(bible).toBeLessThan(fondo);
    expect(html).toContain('id="appearance-preview"');
    expect(html).toContain('class="editor-preview"');
    expect(html).toContain('class="editor-controls"');
  });

  it('places each part of the verse with a horizontal and a vertical control', () => {
    const html = appearanceEditor(state());
    for (const part of ['text', 'reference', 'rule']) {
      expect(html).toContain(`data-scripture="${part}" data-axis="x"`);
      expect(html).toContain(`data-scripture="${part}" data-axis="y"`);
    }
    expect(html).toContain('Distribución general');
    expect(html).toContain('no mueven los versículos');
    expect(html).toContain('id="ap-scripture-referenceFontSize"');
  });
});
