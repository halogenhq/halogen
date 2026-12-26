// @vitest-environment jsdom
import type { FilterValue } from '@halogenhq/core';
import type { FilterOf } from '@halogenhq/core/filters';
import { fireEvent, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { box, draw } from '@/test/draw.svelte';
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
    // P72 detail 14, as Add filter beside them: a labelled button draws no icon.
    it('labels its add buttons without an icon', async () => {
        builder();
        await fireEvent.click(screen.getByRole('button', { name: t('table.filters.query_builder.add_or') }));
        for (const name of ['add_rule', 'add_alternative'] as const) {
            const button = screen.getAllByRole('button', { name: t(`table.filters.query_builder.${name}`) })[0];
            expect(button.querySelector('svg')).toBeNull();
        }
    });
});
