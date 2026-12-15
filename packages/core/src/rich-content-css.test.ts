import { beforeAll, expect, it } from 'vitest';
import { declarations, stylesheet } from '../test/stylesheet';

let css: string;

beforeAll(async () => {
    css = await stylesheet(['rich-content', 'text-lg']);
});

it("sets a line height that a text size beside it, such as a column's, replaces", () => {
    const root = declarations(css, '.rich-content');
    expect(root.get('line-height')).toBe('var(--leading-relaxed)');
    expect(root.has('--tw-leading')).toBe(false);
    expect(css.indexOf('.text-lg {')).toBeGreaterThan(css.indexOf('.rich-content {'));
});

it('clamps to the lines that an element sets', async () => {
    const clamp = declarations(await stylesheet(['line-clamp-(--lines)']), '.line-clamp-\\(--lines\\)');
    expect(clamp.get('-webkit-line-clamp')).toBe('var(--lines)');
    expect(clamp.get('display')).toBe('-webkit-box');
    expect(clamp.get('overflow')).toBe('hidden');
});

it("drops the margins of its first and last blocks after every block's own", () => {
    expect(declarations(css, '.rich-content > :first-child').has('margin-top')).toBe(true);
    expect(declarations(css, '.rich-content > :last-child').has('margin-bottom')).toBe(true);
    expect(css.indexOf('.rich-content > :first-child {')).toBeGreaterThan(
        css.lastIndexOf(".rich-content [data-type='grid'] {"),
    );
});

it("draws links, quotes, code and highlights in the theme's colours", () => {
    const value = (element: string, property: string) => declarations(css, `.rich-content ${element}`).get(property);
    expect(value('a', 'color')).toBe('var(--primary-text)');
    expect(value('blockquote', 'color')).toBe('var(--muted-foreground)');
    expect(value('code', 'background-color')).toBe('var(--muted)');
    expect(value('mark', 'background-color')).toBe('var(--warning-subtle)');
});
