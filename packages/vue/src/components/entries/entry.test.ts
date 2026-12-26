// @vitest-environment jsdom
import type { Component as SchemaComponent, EntryComponent, TextEntry } from '@halogenhq/core';
import { screen, waitFor } from '@testing-library/vue';
import { describe, expect, it } from 'vitest';
import { h, nextTick, shallowRef, type Component, type Slots } from 'vue';
import { EntryView } from '@/components/entries/entry';
import type { EntrySchema } from '@/components/entries/repeatable-entry';
import { render as mount } from '@/test/render';

let unmount = () => {};
const cleanup = () => unmount();

// Draws what `props` holds, which `rerender` replaces.
function render(component: Component, props: object, slots?: Record<string, (scope: never) => unknown>) {
    const given = shallowRef(props);
    const mounted = mount(() => () => h(component, given.value, slots as Slots));
    unmount = mounted.unmount;
    const rerender = async (next: object) => {
        given.value = next;
        await nextTick();
    };
    return { container: mounted.container, rerender };
}

const entry: EntryComponent = { component: 'TextEntry', name: 'views', label: 'Views' };

function shown(value: unknown, component: EntryComponent = entry) {
    render(EntryView, { component, value });
    return screen.getByRole('group', { name: component.label }).querySelector('p')?.textContent;
}

describe('EntryView', () => {
    it('is the container that its images and colors narrow by, which a copy button beside them would empty', () => {
        const color = { component: 'ColorEntry', name: 'views', label: 'Views', copyable: true } as EntryComponent;
        render(EntryView, { component: color, value: '#0ea5e9' });
        const containers = screen.getByRole('group', { name: 'Views' }).querySelectorAll('[class*="@container"]');
        expect([...containers].map((element) => element.className.split(' ').includes('flex-1'))).toEqual([true]);
    });

    it('fills its column with a code, whose copy button stands at the end', () => {
        const code = { component: 'CodeEntry', name: 'views', label: 'Views', copyable: true } as EntryComponent;
        render(EntryView, { component: code, value: '{}' });
        const beside = screen.getByRole('button', { name: 'Copy Views' }).previousElementSibling;
        expect(beside?.className.split(' ')).toContain('flex-1');
    });

    it('clamps text and rich text to their lines, and a list of items to none', () => {
        const clamp = (extra: Partial<TextEntry>, value: unknown) => {
            render(EntryView, { component: { ...entry, lineClamp: 3, ...extra } as EntryComponent, value });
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
        render(EntryView, { component: { ...entry, hiddenLabel: true, alignment: 'end' }, value: 42 });
        const group = screen.getByRole('group', { name: 'Views' });
        expect(screen.getByText('Views').className).toContain('sr-only');
        expect(group.querySelector('.text-end')?.querySelector('p')?.textContent).toBe('42');
        cleanup();
        render(EntryView, { component: { ...entry, inlineLabel: true }, value: 42 });
        const inline = screen.getByRole('group', { name: 'Views' });
        expect(inline.dataset.orientation).toBe('horizontal');
        // The label keeps its column beside a long value, level with its first line.
        expect(inline.className).toContain('items-start');
        expect(inline.className).not.toContain('items-center');
        expect(screen.getByText('Views').className).toContain('flex-none!');
    });

    it('formats its value as a text column does', () => {
        const status: TextEntry = {
            ...entry,
            badge: true,
            labels: [{ value: 'review', label: 'In review' }],
            colors: [{ value: 'review', color: 'warning' }],
        };
        render(EntryView, { component: { component: 'TextEntry', ...status }, value: 'review' });
        expect(screen.getByText('In review').closest('[data-halogen-badge]')?.className).toContain('color-warning');
        cleanup();
        const numeric = { ...entry, numeric: { decimalPlaces: 2 }, suffix: ' min' };
        expect(shown(1234.5, numeric)).toBe(`${(1234.5).toLocaleString(undefined, { minimumFractionDigits: 2 })} min`);
        cleanup();
        const day = new Date('2026-03-04T00:00:00Z').toLocaleString(undefined, {
            dateStyle: 'medium',
            timeZone: 'UTC',
        });
        expect(shown('2026-03-04', { ...entry, format: 'date' })).toBe(day);
    });

    it("shows a value's icon in its badge, or before its text in place of the entry's", async () => {
        const icons = [{ value: 'review', icon: 'eye' as const }];
        const view = (props: Partial<TextEntry>, value = 'review') => ({
            component: { ...entry, component: 'TextEntry', icons, icon: 'circle', ...props },
            value,
        });
        const { container, rerender } = render(EntryView, view({ badge: true }));
        await waitFor(() => expect(container.querySelector('[data-halogen-badge] .lucide-eye')).not.toBeNull());
        expect(container.querySelectorAll('svg')).toHaveLength(1);
        await rerender(view({}));
        await waitFor(() =>
            expect(container.querySelector('p')?.previousElementSibling?.matches('.lucide-eye')).toBe(true),
        );
        await rerender(view({}, 'draft'));
        await waitFor(() => expect(container.querySelector('.lucide-circle')).not.toBeNull());
    });
});

describe('an entry’s presentation', () => {
    it('keeps its value in the foreground under a small muted label', () => {
        render(EntryView, { component: entry, value: 42 });
        expect(screen.getByText('Views').className).toContain('text-muted-foreground');
        expect(screen.getByText('42').closest('.text-foreground')).not.toBeNull();
    });

    it('follows its value with its suffix action as the record offers it', () => {
        const action = { name: 'publish', label: 'Publish', requiresConfirmation: false };
        const component = { ...entry, suffixAction: { action, state: {} } };
        const suffixAction = ({ action }: { action: { label: string } }) => h('button', action.label);
        render(EntryView, { component, value: 42 }, { suffixAction });
        expect(screen.getByRole('button', { name: 'Publish' })).toBeTruthy();
        cleanup();
        render(EntryView, { component: { ...entry, suffixAction: { action } }, value: 42 }, { suffixAction });
        expect(screen.queryByRole('button', { name: 'Publish' })).toBeNull();
    });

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
                EntryView,
                { component, value, nested },
                { schema: ({ states }: EntrySchema) => h('span', String(states.values.body)) },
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
        const rendered: SchemaComponent[] = [];
        render(
            EntryView,
            { component: talks, value: [{ values: { minutes: 45 }, urls: {} }] },
            {
                schema: ({ components }: EntrySchema) => {
                    rendered.push(...components);
                    return null;
                },
            },
        );
        expect(rendered).toMatchObject([{ name: 'minutes', hiddenLabel: true, alignment: 'end' }]);
    });
});
