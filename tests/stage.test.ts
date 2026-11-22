import { describe, expect, it, vi } from 'vitest';
import { defaults } from '../src/shared/contracts';
import type { Slide, Snapshot } from '../src/shared/contracts';
import { stageMarkup } from '../src/ui/stage';

vi.mock('lucide', async importOriginal => ({ ...await importOriginal<typeof import('lucide')>(), createElement: () => ({ outerHTML: '<svg></svg>' }) }));

const verse: Slide = { kind: 'verse', text: 'Lámpara es a mis pies tu palabra.', reference: 'Salmos 119:105', translation: 'RVR' };
const welcome: Slide = { kind: 'welcome', title: 'Bienvenido', subtitle: 'Listo' };

const style = (scripture: object = {}, extra: Partial<Snapshot> = {}) => ({
  settings: { ...defaults.settings, appearance: { ...defaults.settings.appearance, scripture: { ...defaults.settings.appearance.scripture, ...scripture } } },
  backgroundMedia: [],
  ...extra,
});

describe('Given the Bible background is configured apart from the base screen', () => {
  it('places the verse, the reference and the rule with their own coordinates', () => {
    const html = stageMarkup(verse, style({ text: { x: 20, y: 80 }, reference: { x: 70, y: 90 }, rule: { x: 30, y: 10 } }));
    expect(html).toContain('--scripture-text-x:20%');
    expect(html).toContain('--scripture-text-y:80%');
    expect(html).toContain('--scripture-reference-x:70%');
    expect(html).toContain('--scripture-reference-y:90%');
    expect(html).toContain('--scripture-rule-x:30%');
    expect(html).toContain('--scripture-rule-y:10%');
  });

  it('keeps the verse, the reference and the rule hidden when they are turned off', () => {
    const html = stageMarkup(verse, style({ showReference: false, showRule: false, showTranslation: false }));
    expect(html).toContain('class="stage-reference" hidden');
    expect(html).toContain('class="stage-rule" hidden');
    expect(html).not.toContain('stage-translation');
    expect(html).toContain('Lámpara es a mis pies tu palabra.');
  });

  it('scales the verse from the chosen size over the automatic fit', () => {
    expect(stageMarkup(verse, style({ fontSize: 26 }))).toContain('--scripture-scale:0.5');
  });

  it('sizes the citation independently of the verse', () => {
    expect(stageMarkup(verse, style())).toContain('--scripture-reference-font:1.75cqw');
    expect(stageMarkup(verse, style({ referenceFontSize: 48 }))).toContain('--scripture-reference-font:3cqw');
  });

  it('does not reuse the base screen image for the projected verse', () => {
    const asset = { id: '24f1e713-c407-4310-a13d-3285e055737a', name: 'Fondo', kind: 'image' as const, url: 'lumen://backgrounds/a.png' };
    const base = style({}, { backgroundMedia: [asset] });
    base.settings = { ...base.settings, baseScreen: { ...base.settings.baseScreen, imageId: asset.id } };
    expect(stageMarkup(welcome, base)).toContain('base-image-stage');
    expect(stageMarkup(verse, base)).not.toContain('base-image-stage');
    expect(stageMarkup(verse, base)).toContain('--scripture-text-x:50%');
  });
});
