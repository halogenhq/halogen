// @vitest-environment jsdom
import type { Filter, FilterValue } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it } from 'vitest';
import { DateFilter } from '@/components/filters/date-filter';
import { FilterSelect } from '@/components/filters/filter-select';

afterEach(cleanup);

/** Renders a filter over its value in React state, labelled by a heading as the filters' form labels it. */
function Filtered({ filter, initial, control }: { filter: Filter; initial?: FilterValue; control: typeof DateFilter }) {
    const [value, setValue] = useState(initial);
    const Control = control;
    return (
        <>
            <span id="label">{filter.label}</span>
            <Control
                filter={filter}
                value={value}
                onChange={setValue}
                labels={{}}
                optionsUrl="/admin/posts"
                labelId="label"
            />
        </>
    );
}

describe('DateFilter', () => {
    const received: Filter = { component: 'DateFilter', name: 'received', label: 'Received', hasTime: true };

    it('names each end where it shows, and opens the calendar from either end (UX-018)', async () => {
        render(<Filtered filter={received} control={DateFilter} />);
        for (const label of ['From', 'Until']) {
            expect(screen.getByRole('textbox', { name: label }).getAttribute('placeholder')).toBe(label);
        }
        fireEvent.click(screen.getByRole('button', { name: 'Choose a date for Until' }));
        expect(await screen.findByRole('grid')).toBeTruthy();
        expect(screen.getByRole('button', { name: 'Choose a date for Received' })).toBeTruthy();
    });

    it('marks the preset that holds the range as UI SDK writes it (U1)', async () => {
        render(<Filtered filter={{ ...received, hasTime: false }} control={DateFilter} />);
        fireEvent.click(screen.getByRole('button', { name: 'Choose a date for Received' }));
        fireEvent.click(await screen.findByRole('button', { name: 'Today' }));
        fireEvent.click(screen.getByRole('button', { name: 'Choose a date for Received' }));
        const today = await screen.findByRole('button', { name: 'Today' });
        expect(today.getAttribute('data-selected')).toBe('');
        expect(today.className).toMatch(/(^|\s)data-\[selected\]:bg-inset(\s|$)/);
        expect(today.className).not.toMatch(/(^|\s)data-selected:/);
    });
});

describe('FilterSelect, multiple', () => {
    const stage: Filter = { component: 'SelectFilter', name: 'stage', label: 'Stage', multiple: true };
    const options = [
        { value: 'draft', label: 'Draft' },
        { value: 'published', label: 'Published' },
    ];

    it("checks a chosen option's checkbox through the attribute that UI SDK writes (U1)", async () => {
        render(
            <Filtered
                filter={stage}
                initial={['draft']}
                control={(props) => <FilterSelect {...props} options={options} />}
            />,
        );
        fireEvent.click(screen.getByRole('combobox'));
        const draft = await screen.findByRole('option', { name: 'Draft' });
        expect(draft.getAttribute('data-selected')).toBe('');
        const mark = draft.querySelector('[aria-hidden="true"]')!;
        expect(mark.className).toMatch(/(^|\s)in-data-\[selected\]:bg-primary(\s|$)/);
        expect(mark.className).not.toMatch(/(^|\s)in-data-selected:/);
    });
});
