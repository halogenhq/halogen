// @vitest-environment jsdom
import type { Filter, FilterValue } from '@halogenhq/core';
import type { FilterOf } from '@halogenhq/core/filters';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { useState, type ComponentType } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { FilterSelect, type FilterProps } from '@/components/filters/filter-select';
import { FormFilter, type FormQueryFilter } from '@/components/filters/form-filter';
import { FiltersPopup } from '@/components/filters/filters-popup';
import { FilterButton } from '@/components/patterns/filter-button';
import { FiltersPanel } from '@/components/filters/table-filters';
afterEach(cleanup);

// Renders a filter over its value in React state, labelled by a heading as the filters' form labels it.
function Filtered<F extends Filter>({
    filter,
    initial,
    control: Control,
}: {
    filter: F;
    initial?: FilterValue;
    control: ComponentType<FilterProps<F>>;
}) {
    const [value, setValue] = useState(initial);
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

describe('FilterSelect, multiple', () => {
    const stage: FilterOf<'SelectFilter'> = {
        component: 'SelectFilter',
        name: 'stage',
        label: 'Stage',
        multiple: true,
    };
    const options = [
        { value: 'draft', label: 'Draft' },
        { value: 'published', label: 'Published' },
    ];

    it('marks a chosen option through the attribute that UI SDK writes (U1)', async () => {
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
    });
});

describe('FilterButton', () => {
    it('counts the filters that apply after its label, on a phone too', () => {
        render(<FilterButton count={2} />);
        // The name holds the label and the count as they show (WCAG 2.5.3).
        const button = screen.getByRole('button', { name: 'Filters 2' });
        expect(button.querySelector('[data-slot="badge"]')?.textContent).toBe('2');
        cleanup();
        render(<FilterButton count={0} />);
        expect(screen.getByRole('button', { name: 'Filters' }).querySelector('[data-slot="badge"]')).toBeNull();
    });
});

describe('FiltersPanel', () => {
    it('says that its panel and its section are open', () => {
        const featured: Filter = { component: 'TernaryFilter', name: 'featured', label: 'Featured' };
        render(
            <FiltersPanel
                table={{
                    filters: [featured],
                    filtersFormColumns: { default: 1 },
                    filtersFormSchema: [
                        { kind: 'section', heading: 'Segment', collapsible: true, filters: ['featured'] },
                    ],
                }}
                layout="aboveContentCollapsible"
                values={{}}
                labels={{}}
                optionsUrl="/admin/subscribers"
                onApply={() => {}}
                onReset={() => {}}
            />,
        );
        expect(screen.getByRole('button', { name: 'Hide filters', expanded: true })).toBeTruthy();
        expect(screen.getByRole('button', { name: 'Segment', expanded: true })).toBeTruthy();
    });
});

describe('FiltersPopup', () => {
    it("keeps a sheet's close button on the row of its heading and Reset", async () => {
        render(
            <FiltersPopup
                sheet
                table={{
                    filters: [{ component: 'TernaryFilter', name: 'featured', label: 'Featured' }],
                    filtersFormColumns: { default: 1 },
                }}
                layout="dropdown"
                values={{ featured: 'true' }}
                labels={{}}
                optionsUrl="/admin/subscribers"
                onApply={() => {}}
                onReset={() => {}}
            />,
        );
        fireEvent.click(screen.getByRole('button', { name: /^Filters/ }));
        const [close] = await screen.findAllByRole('button', { name: 'Close' });
        const row = close.parentElement!;
        expect(screen.getAllByRole('button', { name: 'Close' })).toHaveLength(1);
        expect(within(row).getByRole('heading', { name: 'Filters' })).toBeTruthy();
        expect(within(row).getByRole('button', { name: 'Reset' })).toBeTruthy();
    });
});

describe('FormFilter', () => {
    const waiting = {
        component: 'QueryFilter',
        name: 'review',
        label: 'Waiting for review',
        form: {
            components: [
                {
                    component: 'Select',
                    name: 'reviewer_id',
                    label: 'Reviewer',
                    relationship: { titleAttribute: 'name' },
                    searchable: true,
                },
                { component: 'DaysField', custom: 'field', name: 'days', label: 'Days' },
            ],
        },
    } as unknown as FormQueryFilter;
    const applied = { reviewer_id: '7', days: '05' };
    const shown = (onChange = vi.fn()) => {
        render(
            <FormFilter
                filter={waiting}
                value={applied}
                applied={applied}
                form={{ values: { reviewer_id: 7, days: 5 }, optionLabels: { reviewer_id: 'Minh' } }}
                onChange={onChange}
                labels={{}}
                optionsUrl="/admin/posts"
            />,
        );
        return onChange;
    };
    const received = vi.fn();
    registerHalogenComponent('DaysField', () =>
        Promise.resolve({
            default: ({ value }: { value: unknown }) => {
                received(value);
                return null;
            },
        }),
    );

    it('gives its fields the values that the server decoded, without a change', async () => {
        const onChange = shown();
        const reviewer = await screen.findByRole<HTMLInputElement>('combobox', { name: 'Reviewer' });
        await waitFor(() => expect(reviewer.value).toBe('Minh'));
        await waitFor(() => expect(received).toHaveBeenLastCalledWith(5));
        expect(onChange).not.toHaveBeenCalled();
    });
});
