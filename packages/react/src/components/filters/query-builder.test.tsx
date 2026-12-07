// @vitest-environment jsdom
import type { Filter, FilterValue } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { QueryBuilderFilter } from '@/components/filters/query-builder';
import translations from '../../../../../crates/halogen/resources/lang/en.json';

afterEach(cleanup);

const t = (key: keyof typeof translations) => translations[key];

const segment: Filter = {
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

/** Renders the builder over a value in React state, as the filters form holds it, recording what it sends. */
function builder(initial?: FilterValue) {
    const onChange = vi.fn<(value: FilterValue | undefined) => void>();
    function Form() {
        const [value, setValue] = useState(initial);
        return (
            <>
                <span id="label">Segment</span>
                <QueryBuilderFilter
                    filter={segment}
                    value={value}
                    onChange={(next) => {
                        onChange(next);
                        setValue(next);
                    }}
                    labels={{}}
                    optionsUrl="/admin/subscribers"
                    labelId="label"
                />
            </>
        );
    }
    render(<Form />);
    return onChange;
}

describe('the query builder', () => {
    it('sends a rule once it says enough to filter, and keeps it while it is written', () => {
        const onChange = builder();
        const group = screen.getByRole('group', { name: 'Segment' });
        expect(within(group).getByText(t('table.filters.query_builder.empty'))).not.toBeNull();

        fireEvent.click(screen.getByRole('button', { name: t('table.filters.query_builder.add_rule') }));
        const rule = screen.getByRole('group', { name: 'Email' });
        expect(
            within(rule).getByRole('combobox', { name: t('table.filters.query_builder.operator') }).textContent,
        ).toBe(t('table.filters.query_builder.contains'));
        expect(onChange).not.toHaveBeenCalled();

        fireEvent.input(within(rule).getByRole('textbox', { name: t('table.filters.query_builder.value') }), {
            target: { value: '@forge.dev' },
        });
        expect(onChange).toHaveBeenLastCalledWith({
            '0': { constraint: 'email', operator: 'contains', value: '@forge.dev' },
        });

        fireEvent.click(within(rule).getByRole('button', { name: t('table.filters.query_builder.remove_rule') }));
        expect(onChange).toHaveBeenLastCalledWith(undefined);
    });

    it('reads the rules back, and holds no more than its maximum', () => {
        builder({
            '0': { constraint: 'confirmed_at', operator: 'is_filled.inverse' },
            '1': { or: { '0': { '0': { constraint: 'status', operator: 'is', value: ['pending'] } } } },
        });
        const confirmed = screen.getByRole('group', { name: 'Confirmed' });
        expect(within(confirmed).getAllByRole('combobox')[1].textContent).toBe(
            t('table.filters.query_builder.is_filled_inverse'),
        );
        expect(within(screen.getByRole('group', { name: 'Status' })).getAllByRole('combobox')[2].textContent).toBe(
            'Pending',
        );
        for (const button of screen.getAllByRole('button', { name: t('table.filters.query_builder.add_rule') }))
            expect(button.hasAttribute('disabled')).toBe(true);
        // A group two levels down can't hold "or" groups of its own.
        expect(screen.getAllByRole('button', { name: t('table.filters.query_builder.add_or') })).toHaveLength(1);
    });
});
