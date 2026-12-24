// @vitest-environment jsdom
import type { Filter, FilterValue } from '@halogenhq/core';
import type { FilterOf } from '@halogenhq/core/filters';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { http } from '@inertiajs/core';
import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { box, draw } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { component, part } from '@/test/parts';
import type { Component } from 'svelte';
import DateFilter from '@/components/filters/date-filter.svelte';
import { FilterCombobox } from '@/components/filters/filter-combobox';
import { FilterSelect } from '@/components/filters/filter-select';
import { FormFilter, type FormQueryFilter } from '@/components/filters/form-filter';
import FiltersPopup from '@/components/filters/filters-popup.svelte';
import PromotedFilters from '@/components/filters/promoted-filters.svelte';
import { FiltersPanel } from '@/components/filters/table-filters';
import { FilterButton } from '@/components/patterns/filter-button';
import { catalogOf } from '@/test/catalog';
import { page } from '@/test/page.svelte';

const render = (view: Component<any>, props: object) => draw(() => part(view, props));

type Filtered = { filter: Filter; control: Component<any>; initial?: FilterValue; given?: object };

// Renders a filter over a value that it changes, labelled by a heading as the filters' form labels it.
function renderFiltered({ filter, control, initial, given }: Filtered) {
    const Filtered = component(() => {
        const value = box(initial);
        return () => [
            part('span', { id: 'label' }, filter.label),
            part(control, {
                ...given,
                filter,
                value: value.current,
                labels: {},
                optionsUrl: '/admin/posts',
                labelId: 'label',
                onChange: (next: FilterValue | undefined) => (value.current = next),
            }),
        ];
    });
    draw(() => part(Filtered));
}

describe('DateFilter', () => {
    const received: FilterOf<'DateFilter'> = {
        component: 'DateFilter',
        name: 'received',
        label: 'Received',
        time: true,
    };

    it('names each end where it shows, and opens the calendar from either end (UX-018)', async () => {
        renderFiltered({ filter: received, control: DateFilter });
        // A visible label names each end, as a form's From and To are, and the placeholder shows the date's format.
        for (const label of ['From', 'To']) {
            const input = screen.getByRole<HTMLInputElement>('textbox', { name: label });
            expect(input.placeholder).toBe('MM/DD/YYYY');
            expect(textOf(input.labels?.[0])).toBe(label);
        }
        await fireEvent.click(screen.getByRole('button', { name: 'Choose a date for To' }));
        expect(await screen.findByRole('grid')).toBeTruthy();
        expect(screen.getByRole('button', { name: 'Choose a date for From' })).toBeTruthy();
    });

    it('marks the preset that holds the range as UI SDK writes it (U1)', async () => {
        renderFiltered({ filter: { ...received, time: false }, control: DateFilter });
        await fireEvent.click(screen.getByRole('button', { name: 'Choose a date for From' }));
        await fireEvent.click(await screen.findByRole('button', { name: 'Today' }));
        await fireEvent.click(screen.getByRole('button', { name: 'Choose a date for From' }));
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
        renderFiltered({ filter: stage, initial: ['draft'], control: FilterSelect, given: { options } });
        await fireEvent.click(screen.getByRole('combobox'));
        const draft = await screen.findByRole('option', { name: 'Draft' });
        expect(draft.getAttribute('data-selected')).toBe('');
        const mark = draft.querySelector('[aria-hidden="true"]')!;
        // The option's own, since a list in a selected tab's panel has another `data-selected` above it.
        expect(mark.classList).toContain('in-[[role=option][data-selected]]:bg-primary');
        // P72 audits 2 and 18: the select and an unchecked mark show the surface under them in dark mode.
        expect(mark.className).not.toContain('dark:bg-input/30');
    });
});

// T35.9: a searchable filter announces what its search finds in the panel's language, not UI SDK's English.
describe('FilterCombobox', () => {
    const stage: FilterOf<'SelectFilter'> = {
        component: 'SelectFilter',
        name: 'stage',
        label: 'Stage',
        searchable: true,
    };
    const options = [
        { value: 'draft', label: 'Draft' },
        { value: 'published', label: 'Published' },
    ];

    const english = page.props.panel;
    afterEach(() => void (page.props.panel = english));

    it("says how many options its search finds in the panel's language", async () => {
        page.props.panel = {
            locale: 'vi',
            catalogUrl: catalogOf({
                'controls.results.one': ':count kết quả',
                'controls.results.other': ':count kết quả',
                'forms.fields.select.empty': 'Không có kết quả',
            }),
            formattingLocale: 'vi',
            timezone: 'UTC',
        } as typeof page.props.panel;
        renderFiltered({ filter: stage, control: FilterCombobox, given: { options } });
        await fireEvent.click(screen.getByText('All'));
        const search = await screen.findByRole('combobox', { name: 'Search Stage' });
        const announced = () => screen.queryAllByRole('status').map((region) => textOf(region) ?? '');
        await fireEvent.input(search, { target: { value: 'pub' } });
        await waitFor(() => expect(announced()).toContain('1 kết quả'), { timeout: 3000 });
        await fireEvent.input(search, { target: { value: 'zz' } });
        await waitFor(() => expect(announced()).toContain('Không có kết quả'), { timeout: 3000 });
    });

    it("shows a choice's label before the server names it", async () => {
        renderFiltered({ filter: stage, control: FilterCombobox, given: { options } });
        await fireEvent.click(screen.getByRole('button', { name: 'Stage All' }));
        await fireEvent.click(await screen.findByRole('option', { name: 'Published' }));
        expect(screen.getByRole('button', { name: 'Stage Published' })).toBeTruthy();
    });
});

describe('FilterButton', () => {
    it('counts the filters that apply after its label, on a phone too', () => {
        const { unmount } = render(FilterButton, { count: 2 });
        // The name holds the label and the count as they show (WCAG 2.5.3).
        const button = screen.getByRole('button', { name: 'Filters 2' });
        expect(textOf(button.querySelector('[data-slot="badge"]'))).toBe('2');
        unmount();
        render(FilterButton, { count: 0 });
        expect(screen.getByRole('button', { name: 'Filters' }).querySelector('[data-slot="badge"]')).toBeNull();
    });
});

describe('FiltersPanel', () => {
    it('says that its panel and its section are open', () => {
        const featured: Filter = { component: 'TernaryFilter', name: 'featured', label: 'Featured' };
        render(FiltersPanel, {
            table: {
                filters: [featured],
                filtersFormColumns: { default: 1 },
                filtersFormSchema: [{ kind: 'section', heading: 'Segment', collapsible: true, filters: ['featured'] }],
            },
            layout: 'aboveContentCollapsible',
            values: {},
            labels: {},
            optionsUrl: '/admin/subscribers',
            onApply: () => {},
            onReset: () => {},
        });
        expect(screen.getByRole('button', { name: 'Hide filters', expanded: true })).toBeTruthy();
        expect(screen.getByRole('button', { name: 'Segment', expanded: true })).toBeTruthy();
    });
});

describe('FiltersPanel in a sidebar', () => {
    it("keeps Apply in reach on the card's own surface", () => {
        render(FiltersPanel, {
            table: {
                filters: [{ component: 'TernaryFilter', name: 'featured', label: 'Featured' }],
                filtersFormColumns: { default: 1 },
                deferFilters: true,
            },
            layout: 'beforeContent',
            values: {},
            labels: {},
            optionsUrl: '/admin/subscribers',
            onApply: () => {},
            onReset: () => {},
        });
        const row = screen.getByRole('button', { name: 'Apply' }).parentElement!;
        expect(row.classList).toContain('in-[aside]:sticky');
        expect(row.classList).toContain('in-[aside]:bg-card');
    });
});

describe('FiltersPopup', () => {
    it("keeps a sheet's close button on the row of its heading and Reset", async () => {
        render(FiltersPopup, {
            sheet: true,
            table: {
                filters: [{ component: 'TernaryFilter', name: 'featured', label: 'Featured' }],
                filtersFormColumns: { default: 1 },
            },
            layout: 'dropdown',
            values: { featured: 'true' },
            labels: {},
            optionsUrl: '/admin/subscribers',
            onApply: () => {},
            onReset: () => {},
        });
        await fireEvent.click(screen.getByRole('button', { name: /^Filters/ }));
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
        render(PromotedFilters, {
            filters: [stage, mine],
            values,
            labels: { stage: { draft: 'Draft' } },
            optionsUrl: '/admin/posts',
            onApply,
        });
        return onApply;
    };

    it('applies a choice at once and keeps the other filters', async () => {
        const onApply = promote({ cover: '1' });
        await fireEvent.click(screen.getByRole('combobox', { name: 'Stage' }));
        await fireEvent.click(await screen.findByRole('option', { name: 'Draft' }));
        expect(onApply).toHaveBeenCalledWith({ cover: '1', stage: 'draft' });
        await fireEvent.click(screen.getByRole('button', { name: 'My posts', pressed: false }));
        expect(onApply).toHaveBeenLastCalledWith({ cover: '1', mine: '1' });
    });

    it('opens the searching list of a filter that searches in one click', async () => {
        const onApply = vi.fn();
        render(PromotedFilters, {
            filters: [{ ...stage, searchable: true }],
            values: {},
            labels: {},
            optionsUrl: '/admin/posts',
            onApply,
        });
        const button = await screen.findByRole('button', { name: 'Stage', expanded: false });
        await fireEvent.click(button);
        expect(await screen.findByRole('combobox', { name: 'Search Stage' })).toBeTruthy();
        await fireEvent.click(screen.getByRole('option', { name: 'Published' }));
        expect(onApply).toHaveBeenCalledWith({ stage: 'published' });
        await waitFor(() => expect(document.activeElement).toBe(button));
    });

    // User report: the select's hidden input after the button took the group's rounded end from it.
    it("rounds the end of the filter's last button, not of the hidden input after it", () => {
        promote({});
        const button = screen.getByRole('combobox', { name: 'Stage' });
        const group = button.parentElement!;
        expect(group.lastElementChild).not.toBe(button);
        expect(group.querySelector(':scope > button:last-of-type')).toBe(button);
        expect(group.classList).toContain('[&>button:last-of-type]:rounded-e-lg!');
    });

    it('says what it keeps, and gives the focus back to its button as it is cleared', async () => {
        const onApply = promote({ stage: 'draft', mine: '1' });
        await fireEvent.click(screen.getByRole('button', { name: 'Remove Stage: Draft' }));
        expect(onApply).toHaveBeenCalledWith({ mine: '1' });
        expect(document.activeElement).toBe(screen.getByRole('combobox', { name: 'Stage: Draft' }));
        await fireEvent.click(screen.getByRole('button', { name: 'My posts', pressed: true }));
        expect(onApply).toHaveBeenLastCalledWith({ stage: 'draft' });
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
        render(FormFilter, {
            filter: waiting,
            value: applied,
            applied,
            form: { values: { reviewer_id: 7, days: 5 }, optionLabels: { reviewer_id: 'Minh' } },
            onChange,
            labels: {},
            optionsUrl: '/admin/posts',
        });
        return onChange;
    };
    const received = vi.fn();
    registerHalogenComponent('DaysField', () =>
        Promise.resolve({
            default: component((props: { value: unknown }) => () => {
                received(props.value);
                return null;
            }),
        }),
    );

    it('gives its fields the values that the server decoded, without a change', async () => {
        const onChange = shown();
        const reviewer = await screen.findByRole<HTMLInputElement>('combobox', { name: 'Reviewer' });
        await waitFor(() => expect(reviewer.value).toBe('Minh'));
        await waitFor(() => expect(received).toHaveBeenLastCalledWith(5));
        expect(onChange).not.toHaveBeenCalled();
    });

    it('searches the options of its selects under the filter', async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify([{ value: '8', label: 'Lan' }]) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const onChange = shown();
        await fireEvent.click(await screen.findByRole('combobox', { name: 'Reviewer' }));
        await fireEvent.click(await screen.findByRole('option', { name: 'Lan' }));
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith({ reviewer_id: '8', days: '5' }));
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({ url: '/admin/posts/filters/review/fields/reviewer_id/options' }),
        );
        vi.restoreAllMocks();
    });
});
