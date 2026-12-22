import { beforeAll, expect, it } from 'vitest';
import { declarations, stylesheet } from '../test/stylesheet';

const header = "[data-slot='section-header']";
const body = "[data-slot='section-body']";
let css: string;

beforeAll(async () => {
    css = await stylesheet(['section-card']);
});

it("keeps a collapsed section's inset under its header, as its hidden body held it", () => {
    const closed = '.section-card[data-closed]';
    expect(
        declarations(css, `${closed} > ${header}, ${closed} > .section-aside > ${header}`).get('padding-bottom'),
    ).toBe('var(--section-inset)');
});

it("keeps a flat section's header, body and footer apart by the card's padding, which it has no inset for", () => {
    const flat = ".section-card[data-variant='flat']";
    const section = declarations(css, flat);
    expect(section.get('--section-inset')).toBe('0px');
    expect(section.get('row-gap')).toBe('var(--section-padding)');
    expect(
        declarations(css, `${flat} > * > ${body} + *, ${flat} > .section-aside > * > ${body} + *`).get('padding-top'),
    ).toBe('var(--section-padding)');
});

it('gives a narrow card a smaller inset, which its parts read, and a flat section none', () => {
    const parts = declarations(
        css,
        ".section-card:not([data-variant='flat']) > *",
        '@container section (width < 30rem)',
    );
    expect(parts.get('--section-inset')).toBe('min(var(--section-padding), 1rem)');
});
