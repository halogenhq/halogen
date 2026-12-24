// @vitest-environment jsdom
import type { FilterValue } from '@halogenhq/core';
import type { FilterOf } from '@halogenhq/core/filters';
import { fireEvent, screen, within } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { box, draw } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { component, part } from '@/test/parts';
import { QueryBuilderFilter } from '@/components/filters/query-builder';
import translations from '@halogenhq/core/lang/en.json';

const t = (key: keyof typeof translations) => translations[key];

const segment: FilterOf<'QueryBuilder'> = {
    component: 'QueryBuilder',
    name: 'builder',
    label: 'Segment',
    maxRules: 2,
    maxDepth: 2,
    constraints: [
        { name: 'email', label: 'Email', kind: 'text', operators: ['contains', 'equals'] },
        {
            name: 'status',
            label: 'Status',
            kind: 'select',
            operators: ['is'],
            options: [
                { value: 'pending', label: 'Pending' },
                { value: 'subscribed', label: 'Subscribed' },
            ],
        },
        { name: 'confirmed_at', label: 'Confirmed', kind: 'date', operators: ['is_filled'] },
    ],
};

// Holds the value in state, as the filters form does, and records what the builder sends.
function builder(initial?: FilterValue) {
    const onChange = vi.fn<(value: FilterValue | undefined) => void>();
    const Built = component(() => {
        const value = box(initial);
        return () => [
            part('span', { id: 'label' }, 'Segment'),
            part(QueryBuilderFilter, {
                filter: segment,
                value: value.current,
                labels: {},
                optionsUrl: '/admin/subscribers',
                labelId: 'label',
                onChange: (next: FilterValue | undefined) => {
                    onChange(next);
                    value.current = next;
                },
            }),
        ];
    });
    draw(() => part(Built));
    return onChange;
}

describe('the query builder', () => {
    it('sends a rule once it says enough to filter, and keeps it while it is written', async () => {
        const onChange = builder();
        const group = screen.getByRole('group', { name: 'Segment' });
        expect(within(group).getByText(t('table.filters.query_builder.empty'))).not.toBeNull();

        await fireEvent.click(screen.getByRole('button', { name: t('table.filters.query_builder.add_rule') }));
        const rule = screen.getByRole('group', { name: 'Email' });
        expect(textOf(within(rule).getByRole('combobox', { name: t('table.filters.query_builder.operator') }))).toBe(
            t('table.filters.query_builder.contains'),
        );
        expect(onChange).not.toHaveBeenCalled();

        await fireEvent.input(within(rule).getByRole('textbox', { name: t('table.filters.query_builder.value') }), {
            target: { value: '@forge.dev' },
        });
        expect(onChange).toHaveBeenLastCalledWith({
            '0': { constraint: 'email', operator: 'contains', value: '@forge.dev' },
        });

        await fireEvent.click(within(rule).getByRole('button', { name: t('table.filters.query_builder.remove_rule') }));
        expect(onChange).toHaveBeenLastCalledWith(undefined);
    });

    it('reads the rules back, and holds no more than its maximum', () => {
        builder({
            '0': { constraint: 'confirmed_at', operator: 'is_filled.inverse' },
            '1': { or: { '0': { '0': { constraint: 'status', operator: 'is', value: ['pending'] } } } },
        });
        const confirmed = screen.getByRole('group', { name: 'Confirmed' });
        expect(textOf(within(confirmed).getAllByRole('combobox')[1])).toBe(
            t('table.filters.query_builder.is_filled_inverse'),
        );
        expect(textOf(within(screen.getByRole('group', { name: 'Status' })).getAllByRole('combobox')[2])).toBe(
            'Pending',
        );
        for (const button of screen.getAllByRole('button', { name: t('table.filters.query_builder.add_rule') }))
            expect(button.hasAttribute('disabled')).toBe(true);
        // The top group holds its "or" groups, and a group two levels down can't hold any of its own.
        expect(screen.queryAllByRole('button', { name: t('table.filters.query_builder.add_or') })).toHaveLength(0);
    });

    it('offers an Or block once per group, whose groups start with a rule, under names apart (UX-041)', async () => {
        builder();
        await fireEvent.click(screen.getByRole('button', { name: t('table.filters.query_builder.add_or') }));
        expect(screen.queryAllByRole('button', { name: t('table.filters.query_builder.add_or') })).toHaveLength(0);
        expect(screen.getAllByRole('group', { name: 'Email' })).toHaveLength(1);
        await fireEvent.click(screen.getByRole('button', { name: t('table.filters.query_builder.add_alternative') }));
        expect(screen.getAllByRole('group', { name: 'Email' })).toHaveLength(2);
        expect(t('table.filters.query_builder.add_alternative')).not.toMatch(/“or”/);
        await fireEvent.click(screen.getByRole('button', { name: t('table.filters.query_builder.remove_groups') }));
        expect(screen.getAllByRole('button', { name: t('table.filters.query_builder.add_or') })).toHaveLength(1);
    });

    // P72 detail 14, as Add filter beside them: a labelled button draws no icon.
    it('labels its add buttons without an icon', async () => {
        builder();
        await fireEvent.click(screen.getByRole('button', { name: t('table.filters.query_builder.add_or') }));
        for (const name of ['add_rule', 'add_alternative'] as const) {
            const button = screen.getAllByRole('button', { name: t(`table.filters.query_builder.${name}`) })[0];
            expect(button.querySelector('svg')).toBeNull();
        }
    });

    it('moves the focus to a rule as it comes, and to the next one or Add rule as one goes', async () => {
        builder();
        const add = screen.getByRole('button', { name: t('table.filters.query_builder.add_rule') });
        await fireEvent.click(add);
        await fireEvent.click(add);
        const [first, second] = screen.getAllByRole('group', { name: 'Email' });
        const field = (rule: HTMLElement) => within(rule).getAllByRole('combobox')[0];
        const remove = (rule: HTMLElement) =>
            fireEvent.click(within(rule).getByRole('button', { name: t('table.filters.query_builder.remove_rule') }));
        expect(document.activeElement).toBe(field(second));
        await remove(first);
        expect(document.activeElement).toBe(field(second));
        await remove(second);
        expect(document.activeElement).toBe(add);
    });

    it('keeps a rule and its focus in place as a rule before it goes (U14)', async () => {
        builder({
            '0': { constraint: 'email', operator: 'contains', value: 'forge' },
            '1': { constraint: 'confirmed_at', operator: 'is_filled' },
        });
        const confirmed = within(screen.getByRole('group', { name: 'Confirmed' })).getAllByRole('combobox')[0];
        confirmed.focus();
        await fireEvent.click(
            within(screen.getByRole('group', { name: 'Email' })).getByRole('button', {
                name: t('table.filters.query_builder.remove_rule'),
            }),
        );
        expect(within(screen.getByRole('group', { name: 'Confirmed' })).getAllByRole('combobox')[0]).toBe(confirmed);
        expect(document.activeElement).toBe(confirmed);
    });
});
