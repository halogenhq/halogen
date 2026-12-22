// @vitest-environment jsdom
import { checkDirection, checkServer, mount } from '@ui-sdk/core/testing';
import { describe, expect, it, vi } from 'vitest';
import { iconGrid } from './icon-grid';

const names = ['anvil', 'bell', 'cat', 'dog', 'egg'];
const markup = `<root>${[0, 1]
    .map(
        (row) =>
            `<row id="${row}" index="${row}" start="${row * 40}">${names
                .slice(row * 3, row * 3 + 3)
                .map((name, col) => `<cell id="${row}:${col}" value="${name}" row="${row}" col="${col}">${name}</cell>`)
                .join('')}</row>`,
    )
    .join('')}</root>`;
const options = { count: names.length, columns: 3, cellSize: 40 };

describe('iconGrid', () => {
    it('is one tab stop, which the arrows move by row and column but not past the last icon', async () => {
        const view = mount(iconGrid, options, markup);
        try {
            expect(view.part('root')!.getAttribute('aria-rowcount')).toBe('2');
            await view.keys('Tab');
            expect(document.activeElement).toBe(view.part('cell', '0:0'));
            await view.keys('ArrowRight', 'ArrowDown');
            expect(document.activeElement).toBe(view.part('cell', '1:1'));
            await view.keys('ArrowRight');
            expect(document.activeElement, 'no icon is there').toBe(view.part('cell', '1:1'));
            await view.keys('Home');
            expect(document.activeElement).toBe(view.part('cell', '1:0'));
        } finally {
            view.unmount();
        }
    });

    it('gives the icon that Enter or a click chooses', async () => {
        const onSelect = vi.fn();
        const view = mount(iconGrid, { ...options, onSelect }, markup);
        try {
            view.part('cell', '0:0')!.focus();
            await view.keys('ArrowRight', 'Enter');
            await view.click(view.part('cell', '1:0')!);
            expect(onSelect.mock.calls.map(([value]) => value as string)).toEqual(['bell', 'dog']);
        } finally {
            view.unmount();
        }
    });

    it('renders one tab stop on the server, and moves by the reading direction', async () => {
        const html = checkServer(iconGrid, options, markup);
        expect(html.match(/tabindex="0"/g)).toHaveLength(1);
        await checkDirection(iconGrid, options, markup);
    });
});
