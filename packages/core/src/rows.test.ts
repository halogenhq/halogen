// @vitest-environment jsdom
import { checkServer, mount } from '@ui-sdk/core/testing';
import { describe, expect, it, vi } from 'vitest';
import { rows } from './rows';

const markup = `<root>
    <row value="7" index="0"><a href="/posts/7">Launch notes</a></row>
    <row value="3" index="1"><a href="/posts/3">Changelog</a></row>
    <row value="9" index="2"><a href="/posts/9">Roadmap</a></row>
</root>`;

describe('rows', () => {
    it('is one tab stop, keyed by record, which ↑, ↓, Home and End move', async () => {
        const view = mount(rows, {}, markup);
        try {
            const tabbable = () => ['7', '3', '9'].filter((key) => view.part('row', key)!.tabIndex === 0);
            expect(tabbable()).toEqual(['7']);
            await view.keys('Tab', 'ArrowDown');
            expect(document.activeElement).toBe(view.part('row', '3'));
            expect(tabbable()).toEqual(['3']);
            await view.keys('End');
            expect(document.activeElement).toBe(view.part('row', '9'));
            await view.keys('ArrowUp', 'Home');
            expect(document.activeElement).toBe(view.part('row', '7'));
        } finally {
            view.unmount();
        }
    });

    it('selects a row with Space or x, and follows its link with Enter', async () => {
        const onRowToggle = vi.fn();
        const view = mount(rows, { onRowToggle }, markup);
        const link = view.part('row', '3')!.querySelector('a')!;
        const follow = vi.fn((event: Event) => event.preventDefault());
        link.addEventListener('click', follow);
        try {
            view.part('row', '3')!.focus();
            await view.keys('Space', 'x', 'Enter');
            expect(onRowToggle.mock.calls).toEqual([['3'], ['3']]);
            expect(follow).toHaveBeenCalledTimes(1);
        } finally {
            view.unmount();
        }
    });

    it('opens and closes a branch with Right and Left, which swap right to left and leave a leaf as it is', async () => {
        const onBranchToggle = vi.fn();
        const view = mount(rows, { onBranchToggle }, markup);
        try {
            view.part('row', '3')!.setAttribute('aria-expanded', 'true');
            view.part('row', '3')!.focus();
            await view.keys('ArrowRight', 'ArrowLeft');
            view.part('row', '9')!.focus();
            await view.keys('ArrowRight');
            view.part('row', '3')!.focus();
            view.root.dir = 'rtl';
            await view.keys('ArrowRight');
            expect(onBranchToggle.mock.calls).toEqual([
                ['3', true],
                ['3', false],
                ['3', false],
            ]);
        } finally {
            view.unmount();
        }
    });

    // A column of rows has no reading direction, so checkDirection, which needs Left and Right to move, doesn't apply.
    it('renders one tab stop on the server, and leaves Left and Right to the page', async () => {
        const html = checkServer(rows, {}, markup);
        expect(html.match(/tabindex="0"/g)).toHaveLength(1);
        const view = mount(rows, {}, markup);
        try {
            view.root.dir = 'rtl';
            view.part('row', '3')!.focus();
            await view.keys('ArrowLeft', 'ArrowRight');
            expect(document.activeElement).toBe(view.part('row', '3'));
        } finally {
            view.unmount();
        }
    });
});
