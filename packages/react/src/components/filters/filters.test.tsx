// @vitest-environment jsdom
import type { Filter, FilterValue } from '@halogenhq/core';
import type { FilterOf } from '@halogenhq/core/filters';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { useState, type ComponentType } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { DateFilter } from '@/components/filters/date-filter';
import { FilterSelect, type FilterProps } from '@/components/filters/filter-select';
import { FormFilter, type FormQueryFilter } from '@/components/filters/form-filter';
import { PromotedFilters } from '@/components/filters/promoted-filters';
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

describe('DateFilter', () => {
    const received: FilterOf<'DateFilter'> = {
        component: 'DateFilter',
        name: 'received',
        label: 'Received',
        time: true,
    };

    it('marks the preset that holds the range as UI SDK writes it (U1)', async () => {
        render(<Filtered filter={{ ...received, time: false }} control={DateFilter} />);
        fireEvent.click(screen.getByRole('button', { name: 'Choose a date for From' }));
        fireEvent.click(await screen.findByRole('button', { name: 'Today' }));
        fireEvent.click(screen.getByRole('button', { name: 'Choose a date for From' }));
        const today = await screen.findByRole('button', { name: 'Today' });
        expect(today.getAttribute('data-selected')).toBe('');
        expect(today.querySelector('svg')?.classList).toContain('group-data-[selected]/preset:visible');
    });
});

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
        // The option's own, since a list in a selected tab's panel has another `data-selected` above it.
        expect(mark.classList).toContain('in-[[role=option][data-selected]]:bg-primary');
        // P72 audits 2 and 18: the select and an unchecked mark show the surface under them in dark mode.
        expect(mark.className).not.toContain('dark:bg-input/30');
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

describe('FiltersPanel in a sidebar', () => {
    it("keeps Apply in reach on the card's own surface", () => {
        render(
            <FiltersPanel
                table={{
                    filters: [{ component: 'TernaryFilter', name: 'featured', label: 'Featured' }],
                    filtersFormColumns: { default: 1 },
                    deferFilters: true,
                }}
                layout="beforeContent"
                values={{}}
                labels={{}}
                optionsUrl="/admin/subscribers"
                onApply={() => {}}
                onReset={() => {}}
            />,
        );
        const row = screen.getByRole('button', { name: 'Apply' }).parentElement!;
        expect(row.classList).toContain('in-[aside]:sticky');
        expect(row.classList).toContain('in-[aside]:bg-card');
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
        expect(row.classList).toContain('items-center');
    });
});

describe('PromotedFilters', () => {
    const stage: Filter = {
        component: 'SelectFilter',
        name: 'stage',
        label: 'Stage',
        options: { draft: 'Draft', published: 'Published' },
    };
    const mine: Filter = { component: 'QueryFilter', name: 'mine', label: 'My posts', toggle: true };
    const promote = (values: Record<string, FilterValue>) => {
        const onApply = vi.fn();
        render(
            <PromotedFilters
                filters={[stage, mine]}
                values={values}
                labels={{ stage: { draft: 'Draft' } }}
                optionsUrl="/admin/posts"
                onApply={onApply}
            />,
        );
        return onApply;
    };

    // User report: the select's hidden input after the button took the group's rounded end from it.
    it("rounds the end of the filter's last button, not of the hidden input after it", () => {
        promote({});
        const button = screen.getByRole('combobox', { name: 'Stage' });
        const group = button.parentElement!;
        expect(group.lastElementChild).not.toBe(button);
        expect(group.querySelector(':scope > button:last-of-type')).toBe(button);
        expect(group.classList).toContain('[&>button:last-of-type]:rounded-e-lg!');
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
