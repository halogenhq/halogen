import { beforeAll, expect, it } from 'vitest';
import { declarations, stylesheet } from '../test/stylesheet';

const wide = '@container (width >= 32rem)';
const phone = '@media (width < 40rem)';
let css: string;

beforeAll(async () => {
    css = await stylesheet(['page-header-row', 'page-header-text', 'page-header-description', 'page-header-actions']);
});

// A tall actions block or a two-line description no longer pulls the title down to its last row.
it("tops the title's row and centres the actions on the title's first line", () => {
    expect(declarations(css, '.page-header-row', wide).get('align-items')).toBe('flex-start');
    expect(declarations(css, '.page-header-actions').get('align-items')).toBe('center');
    // The scale's line height has no unit, and the page title's role is a length.
    expect(declarations(css, '.page-header-actions', wide).get('min-height')).toBe(
        'calc(var(--text-xl) * var(--text-xl--line-height))',
    );
    expect(declarations(css, '.page-header-actions', '@media (width >= 40rem)').get('min-height')).toBe(
        'var(--text-page-title--line-height)',
    );
});

it('takes no gap of the row for actions that the user may run none of', () => {
    expect(declarations(css, '.page-header-actions:empty').get('display')).toBe('none');
});

it("puts a phone's actions on the title's line, before the description", () => {
    expect(declarations(css, '.page-header-row', phone).get('flex-wrap')).toBe('wrap');
    expect(declarations(css, '.page-header-text', phone).get('display')).toBe('contents');
    expect(declarations(css, '.page-header-actions', phone).get('order')).toBe('1');
    expect(declarations(css, '.page-header-description', phone).get('order')).toBe('2');
});
