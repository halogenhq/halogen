// @vitest-environment jsdom
import type { Component, EntryComponent, TextEntry } from '@halogenhq/core';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { EntryView } from '@/components/entries/entry';
afterEach(cleanup);

const entry: EntryComponent = { component: 'TextEntry', name: 'views', label: 'Views' };

describe('EntryView', () => {
    it('clamps text and rich text to their lines, and a list of items to none', () => {
        const clamp = (extra: Partial<TextEntry>, value: unknown) => {
            render(<EntryView component={{ ...entry, lineClamp: 3, ...extra } as EntryComponent} value={value} />);
            const group = screen.getByRole('group', { name: 'Views' });
            const lines = group
                .querySelector<HTMLElement>('.line-clamp-\\(--lines\\)')
                ?.style.getPropertyValue('--lines');
            cleanup();
            return lines;
        };
        expect(clamp({}, 'A long note')).toBe('3');
        expect(clamp({ html: true }, '<p>A long note</p>')).toBe('3');
        expect(clamp({ list: true }, ['A long note'])).toBeUndefined();
        expect(clamp({ wrap: false }, 'A long note')).toBeUndefined();
    });

    it('keeps a hidden label for screen readers, and lays an inline one beside the value', () => {
        render(<EntryView component={{ ...entry, hiddenLabel: true, alignment: 'end' }} value={42} />);
        const group = screen.getByRole('group', { name: 'Views' });
        expect(screen.getByText('Views').className).toContain('sr-only');
        expect(group.querySelector('.text-end')?.querySelector('p')?.textContent).toBe('42');
        cleanup();
        render(<EntryView component={{ ...entry, inlineLabel: true }} value={42} />);
        const inline = screen.getByRole('group', { name: 'Views' });
        // Beside the value once their grid is wide enough, and above it until then.
        expect(inline.dataset.orientation).toBe('vertical');
    });

    it("sets a badge in its value's colour", () => {
        const status: TextEntry = {
            ...entry,
            badge: true,
            labels: [{ value: 'review', label: 'In review' }],
            colors: [{ value: 'review', color: 'warning' }],
        };
        render(<EntryView component={{ component: 'TextEntry', ...status }} value="review" />);
        expect(screen.getByText('In review').closest('[data-halogen-badge]')?.className).toContain('color-warning');
    });
});

describe('an entry’s presentation', () => {
    it('draws its items as rows between hairlines inside a card, under hairlines in a grid there, and as cards outside one', () => {
        const comments = {
            component: 'RepeatableEntry',
            name: 'comments',
            label: 'Comments',
            columns: {},
            children: [{ component: 'TextEntry', name: 'body', label: 'Body' }],
        } as unknown as EntryComponent;
        const value = [
            { values: { body: 'First!' }, urls: {} },
            { values: { body: 'Second' }, urls: {} },
        ];
        const items = (component: EntryComponent, nested?: boolean) => {
            render(
                <EntryView
                    component={component}
                    value={value}
                    nested={nested}
                    renderSchema={(_children, _columns, states) => <span>{String(states.values.body)}</span>}
                />,
            );
            const shown = ['First!', 'Second'].map((body) => screen.getByText(body).parentElement!);
            cleanup();
            return shown[0].className.split(' ');
        };
        const card = 'rounded-lg';
        expect(items(comments, true)).toContain('border-b');
        expect(items(comments, true)).not.toContain(card);
        // In a grid inside a card, each item sits under a hairline, so that one never runs into the next.
        const grid = { ...comments, grid: { default: 2 } } as EntryComponent;
        expect(items(grid, true)).toContain('border-t');
        expect(items(grid, true)).not.toContain(card);
        expect(items(comments)).toEqual(expect.arrayContaining([card, 'border']));
        for (const plain of [comments, grid]) {
            expect(items({ ...plain, contained: false } as EntryComponent, true).join(' ')).not.toMatch(/\bborder/);
        }
    });

    it('aligns a table column’s cells as its header', () => {
        const talks = {
            component: 'RepeatableEntry',
            name: 'talks',
            label: 'Talks',
            columns: {},
            grid: {},
            children: [{ component: 'TextEntry', name: 'minutes', label: 'Minutes' }],
            table: [{ label: 'Minutes', alignment: 'end' }],
        } as unknown as EntryComponent;
        const rendered: Component[] = [];
        render(
            <EntryView
                component={talks}
                value={[{ values: { minutes: 45 }, urls: {} }]}
                renderSchema={(children) => {
                    rendered.push(...children);
                    return null;
                }}
            />,
        );
        expect(rendered).toMatchObject([{ name: 'minutes', hiddenLabel: true, alignment: 'end' }]);
    });
});
