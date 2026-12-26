// @vitest-environment jsdom
import type { ActivityChange } from '@halogenhq/core';
import { fireEvent, screen } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import { ActivityChanges } from '@/components/activity-timeline';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => ({
        url: '/admin/posts/4',
        props: { panel: { locale: 'en', catalogUrl: english, timezone: 'UTC' } },
    }),
}));

afterEach(cleanup);

const change = (props: Partial<ActivityChange>): ActivityChange => ({
    field: 'title',
    label: 'Title',
    old: null,
    new: null,
    ...props,
});

describe('ActivityChanges', () => {
    it('shows each field under its label, from its old value to its new one', async () => {
        await render(() => h(ActivityChanges, { changes: [change({ old: 'Draft', new: 'Final' })] }));
        expect(screen.getByText('Title')).toBeTruthy();
        expect(screen.getByText('Draft').closest('del')).toBeTruthy();
        expect(screen.getByText('Final').closest('ins')).toBeTruthy();
    });

    it('says only that a secret value changed', async () => {
        await render(() =>
            h(ActivityChanges, { changes: [change({ field: 'password', label: 'Password', masked: true })] }),
        );
        expect(screen.getByText('changed')).toBeTruthy();
        expect(screen.queryByText('Empty')).toBeNull();
    });

    it('keeps a long value behind "Show the change"', async () => {
        const body = 'word '.repeat(40).trim();
        await render(() =>
            h(ActivityChanges, { changes: [change({ field: 'body', label: 'Body', old: body, new: `${body}!` })] }),
        );
        expect(screen.queryByText(`${body}!`)).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'Show the change' }));
        expect(screen.getByText(`${body}!`)).toBeTruthy();
    });

    const show = (changes: ActivityChange[]) => render(() => h(ActivityChanges, { changes }));
    const agenda = {
        component: 'Repeater',
        name: 'agenda_items',
        label: 'Agenda',
        required: false,
        columns: {},
        itemLabel: 'title',
        children: [
            { component: 'TextInput', name: 'title', label: 'Title', required: false },
            { component: 'TextInput', name: 'minutes', label: 'Minutes', required: false },
        ],
    } as unknown as ActivityChange['component'];
    const items = (old: unknown, current: unknown) =>
        change({
            field: 'agenda_items',
            label: 'Agenda',
            component: agenda,
            itemKeys: { agenda_items: 'id' },
            old,
            new: current,
        });
    // What the eye reads, without the label that a value repeats for a screen reader.
    const textOf = (element: Element) => {
        const shown = element.cloneNode(true) as Element;
        for (const hidden of shown.querySelectorAll('.sr-only')) hidden.remove();
        return shown.textContent;
    };

    it('says which items changed, and shows their changed fields alone', async () => {
        const old = [{ id: 1 }, { id: 2, title: 'Talk', minutes: 25 }, { id: 3, title: 'Drinks', minutes: 45 }];
        const current = [
            { id: 2, title: 'Talk', minutes: 35 },
            { id: 1 },
            { id: 4, title: 'Lightning talks', minutes: 15 },
        ];
        await show([items(old, current)]);
        const [talk, added, removed] = screen.getAllByRole('listitem');
        expect(textOf(talk)).toBe('TalkMinutes2535');
        expect(screen.getByText('25').closest('del')).toBeTruthy();
        expect(screen.getByText('35').closest('ins')).toBeTruthy();
        expect(textOf(added)).toBe('Added Lightning talksMinutes15');
        expect(textOf(removed)).toBe('Removed DrinksMinutes45');
        expect(screen.getByText('Changed the order')).toBeTruthy();
    });

    it('shows ten items, and the rest behind a button', async () => {
        const many = Array.from({ length: 12 }, (_, id) => ({ id, title: `Slot ${id}` }));
        await show([items([], many)]);
        expect(screen.queryByText('Added Slot 11')).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'Show 2 more changes' }));
        expect(screen.getByText('Added Slot 11')).toBeTruthy();
    });

    it('names the records that a write linked, unlinked or chose', async () => {
        const select = (name: string) =>
            ({ component: 'Select', name, label: name, required: false }) as unknown as ActivityChange['component'];
        const labels = (...pairs: [string, string][]) => pairs.map(([value, label]) => ({ value, label }));
        await show([
            change({
                field: 'tags',
                label: 'Tags',
                component: select('tags'),
                old: ['1', '4'],
                new: ['4', '2', '3'],
                optionLabels: { tags: labels(['1', 'PHP'], ['2', 'Rust'], ['3', 'Go']) },
            }),
            change({
                field: 'reviewer_id',
                label: 'Reviewer',
                component: select('reviewer_id'),
                old: 2,
                new: 5,
                optionLabels: { reviewer_id: labels(['2', 'Minh Nguyen']) },
            }),
        ]);
        expect(screen.getAllByRole('listitem').map(textOf)).toEqual(['Added Rust, Go', 'Removed PHP']);
        expect(screen.getByText('Minh Nguyen').closest('del')).toBeTruthy();
        expect(screen.getByText('5').closest('ins')).toBeTruthy();
    });
});
