import { readdirSync, readFileSync } from 'node:fs';
import { http } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
    besideFrom,
    changedFilters,
    chosenSummary,
    createFilterLabels,
    defersFilters,
    EMPTY_OPTION,
    filterParams,
    formFilterRecord,
    formFilterState,
    formFilterValue,
    filtersFormParts,
    filtersInlineFrom,
    indicatorOf,
    isBuiltinFilter,
    isCollapsible,
    isCustomFilter,
    opensFilters,
    shownFilters,
    sidebarSide,
    searchesOptions,
    searchesServer,
    selectOptions,
    ternaryOptions,
    unreadFilters,
    toList,
    type FilterOf,
    hasFilterForm,
    isWritten,
} from './filters';
import { isBuiltinFilterName } from './components';
import type { MessageKey } from './i18n';
import type { Filter } from './contract.gen';

const t = (key: MessageKey, replacements: Record<string, string | number> = {}) =>
    `${key}${Object.entries(replacements)
        .map(([name, value]) => ` ${name}=${value}`)
        .join('')}`;

const stage: FilterOf<'SelectFilter'> = {
    component: 'SelectFilter',
    name: 'stage',
    label: 'Stage',
    multiple: true,
    options: { pitch: 'Pitch', ready: 'Ready' },
};

function corpusFilters(): Filter[] {
    const corpus = new URL('../../../conformance/corpus/v1/', import.meta.url);
    return readdirSync(corpus)
        .filter((file) => file.endsWith('.json'))
        .flatMap((file) => {
            const { cases } = JSON.parse(readFileSync(new URL(file, corpus), 'utf8')) as {
                cases: { resource?: { table: { filters: Filter[] } } }[];
            };
            return cases.flatMap((testCase) => testCase.resource?.table.filters ?? []);
        });
}

describe('filtersInlineFrom', () => {
    it('is the width from which no filter waits behind the button', () => {
        const table = (...promoted: boolean[]) => ({
            filtersLayout: 'dropdown' as const,
            filters: promoted.map((is, index) => ({
                component: 'QueryFilter',
                name: `f${index}`,
                promoted: is,
            })) as never[],
        });
        expect(filtersInlineFrom(table(true, true), null)).toBe('3xl');
        expect(filtersInlineFrom(table(true, false), null)).toBeNull();
        expect(filtersInlineFrom(table(false), '4xl')).toBe('4xl');
    });
});

describe('the filter guards', () => {
    const near: Filter = { component: 'VenueRadius', name: 'near', label: 'Near', custom: 'filter', props: {} };
    const stars: Filter = { component: 'acme::Stars', name: 'stars', label: 'Stars', max: 5 };

    it("tell Halogen's filters by their component, which every built-in of the corpus has", () => {
        const builtins = corpusFilters();
        expect(new Set(builtins.map((filter) => filter.component))).toEqual(
            new Set(['TernaryFilter', 'TrashedFilter', 'SelectFilter', 'QueryFilter', 'QueryBuilder', 'DateFilter']),
        );
        for (const filter of builtins) {
            expect([filter.name, isBuiltinFilter(filter), isCustomFilter(filter)]).toEqual([filter.name, true, false]);
        }
        expect(isBuiltinFilterName('QueryBuilder')).toBe(true);
        expect(isBuiltinFilterName('constructor')).toBe(false);
    });

    it("tell a host's filter from a plugin's, which neither is a built-in", () => {
        expect([isBuiltinFilter(near), isCustomFilter(near)]).toEqual([false, true]);
        expect([isBuiltinFilter(stars), isCustomFilter(stars)]).toEqual([false, false]);
    });
});

describe('filters', () => {
    it('show where the layout says, behind the trigger where the region is too narrow to hold them beside the list', () => {
        expect([besideFrom('dropdown'), besideFrom('modal')]).toEqual([null, null]);
        expect([besideFrom('aboveContent'), besideFrom('belowContent')]).toEqual(['3xl', '3xl']);
        expect([besideFrom('beforeContent'), besideFrom('afterContentCollapsible')]).toEqual(['4xl', '4xl']);
        expect([opensFilters('modal'), opensFilters('belowContent')]).toEqual([true, false]);
        expect([
            sidebarSide('beforeContentCollapsible'),
            sidebarSide('afterContent'),
            sidebarSide('aboveContent'),
        ]).toEqual(['start', 'end', null]);
        expect([isCollapsible('aboveContentCollapsible'), isCollapsible('beforeContent')]).toEqual([true, false]);
    });

    it('wait for Apply behind a Filters button, unless the table says otherwise', () => {
        expect(defersFilters({}, 'dropdown')).toBe(true);
        expect(defersFilters({}, 'modal')).toBe(true);
        expect(defersFilters({}, 'beforeContent')).toBe(false);
        expect(defersFilters({ deferFilters: true }, 'beforeContent')).toBe(true);
        expect(defersFilters({ deferFilters: false }, 'dropdown')).toBe(false);
        expect(changedFilters({ stage: ['pitch'], a: '1' }, { stage: ['pitch'], b: '1' })).toBe(2);
        expect(
            changedFilters({ builder: { '0': { constraint: 'x' } } }, { builder: { '0': { constraint: 'x' } } }),
        ).toBe(0);
    });

    it('show those always on, set or added once one is always on', () => {
        const status: Filter = { ...stage, name: 'status', alwaysOn: true };
        const confirmed: Filter = { ...stage, name: 'confirmed' };
        const created: Filter = { ...stage, name: 'created' };
        const filters = [confirmed, status, created];
        expect(shownFilters([confirmed, created], {}, [])).toEqual([confirmed, created]);
        expect(shownFilters(filters, {}, [])).toEqual([status]);
        expect(shownFilters(filters, { created: 'x' }, ['confirmed'])).toEqual(filters);
    });

    it('lay out the parts of the filters form, then the filters no part names', () => {
        const a: Filter = { ...stage, name: 'a' };
        const b: Filter = { ...stage, name: 'b' };
        const c: Filter = { ...stage, name: 'c' };
        const section = { kind: 'section' as const, heading: 'B and A', filters: ['b', 'a'] };
        const grid = { kind: 'grid' as const, columns: { sm: 2 }, filters: ['gone'] };
        expect(filtersFormParts([a, b, c], [section, grid])).toEqual([
            { part: section, filters: [b, a] },
            { part: null, filters: [c] },
        ]);
        expect(filtersFormParts([a], undefined)).toEqual([{ part: null, filters: [a] }]);
    });

    it('take a custom filter’s form values as text, leaving out the empty ones', () => {
        expect(formFilterValue({ min: 5, max: null, exact: '', tags: ['a', null], on: true })).toEqual({
            min: '5',
            tags: ['a'],
            on: 'true',
        });
        expect(formFilterValue({ min: null })).toBeUndefined();
        expect(formFilterRecord({ min: '5' })).toEqual({ min: '5' });
        expect(formFilterRecord('5')).toEqual({});
    });

    it('start a form with the values that the server decoded, and the text of a field that has changed since', () => {
        const applied = { km: '05', user_id: '7' };
        const form = { values: { km: 5, user_id: 7 }, optionLabels: { user_id: 'Ada' } };
        expect(formFilterState(applied, applied, form)).toEqual({
            record: { km: 5, user_id: 7 },
            optionLabels: { user_id: 'Ada' },
        });
        expect(formFilterState({ km: '05', user_id: '8' }, applied, form)).toEqual({
            record: { km: 5, user_id: '8' },
            optionLabels: {},
        });
        expect(formFilterState({ km: '05' }, applied, form)).toEqual({ record: { km: 5 }, optionLabels: {} });
        expect(formFilterState(applied, applied, undefined)).toEqual({ record: applied, optionLabels: {} });
    });

    it('travel in the query string by nested keys', () => {
        expect(filterParams('filter[status]', 'draft')).toEqual([['filter[status]', 'draft']]);
        expect(filterParams('filter[stage]', ['pitch', 'ready'])).toEqual([
            ['filter[stage][]', 'pitch'],
            ['filter[stage][]', 'ready'],
        ]);
        expect(filterParams('filter[builder]', { '0': { constraint: 'email', value: ['a'] } })).toEqual([
            ['filter[builder][0][constraint]', 'email'],
            ['filter[builder][0][value][]', 'a'],
        ]);
    });

    it('list a select filter’s options after its empty choice', () => {
        expect(selectOptions({ ...stage, emptyOption: true }, t)).toEqual([
            { value: EMPTY_OPTION, label: 'table.filters.none' },
            { value: 'pitch', label: 'Pitch' },
            { value: 'ready', label: 'Ready' },
        ]);
        expect(toList(undefined)).toEqual([]);
        expect(toList('a')).toEqual(['a']);
    });

    it('word a trashed filter’s choices in the panel’s words', () => {
        const trashed: FilterOf<'TrashedFilter'> = {
            component: 'TrashedFilter',
            name: 'trashed',
            label: 'Deleted comments',
        };
        expect(ternaryOptions(trashed, t)).toEqual([
            { value: '1', label: 'table.filters.trashed.with' },
            { value: '0', label: 'table.filters.trashed.only' },
        ]);
        expect(indicatorOf(trashed, '0', { 0: 'Only' }, t)).toBe(
            'table.filters.indicator label=Deleted comments value=Only',
        );
        expect(indicatorOf(trashed, [], {}, t)).toBe(
            'table.filters.indicator label=Deleted comments value=table.filters.trashed.without',
        );
    });

    it('search their options above seven, or when they search the server', () => {
        const eight = Array.from({ length: 8 }, (_, index) => ({ value: `${index}`, label: `${index}` }));
        expect(searchesOptions(stage, eight.slice(0, 7))).toBe(false);
        expect(searchesOptions(stage, eight)).toBe(true);
        expect(searchesOptions({ ...stage, searchable: true }, [])).toBe(true);
        const { options: _, ...withoutOptions } = stage;
        const relationship = { name: 'user', titleAttribute: 'name' };
        expect(searchesOptions({ ...withoutOptions, relationship }, [])).toBe(true);
        expect(searchesServer({ ...withoutOptions, relationship })).toBe(true);
        expect(searchesServer({ ...withoutOptions, searchResults: true })).toBe(true);
        expect(searchesServer(stage)).toBe(false);
    });

    it('sum up their chosen values: one by its label, several by their count', () => {
        const labels = { pitch: 'Pitch', ready: 'Ready' };
        expect(chosenSummary(stage, undefined, labels, t)).toBe('table.filters.all');
        expect(chosenSummary({ ...stage, placeholder: 'Any stage' }, [], labels, t)).toBe('Any stage');
        expect(chosenSummary(stage, ['pitch'], labels, t)).toBe('Pitch');
        expect(chosenSummary(stage, ['pitch', 'ready'], labels, t)).toBe('table.filters.selected count=2');
    });

    it('say what each chip keeps', () => {
        const received: FilterOf<'DateFilter'> = { component: 'DateFilter', name: 'created_at', label: 'Received' };
        expect(indicatorOf(received, '2026-01-01T09:00..2026-01-02', {}, t)).toBe(
            'table.filters.date.range_indicator label=Received from=2026-01-01 09:00 until=2026-01-02',
        );
        expect(indicatorOf(received, 'last_7_days', {}, t)).toBe(
            'table.filters.indicator label=Received value=table.filters.date.last_7_days',
        );
        expect(indicatorOf(received, '..2026-01-02', {}, t)).toBe(
            'table.filters.date.until_indicator label=Received until=2026-01-02',
        );
        expect(indicatorOf(stage, ['pitch', 'gone'], { pitch: 'Pitch' }, t)).toBe(
            'table.filters.indicator label=Stage value=Pitch, gone',
        );
        const segment: FilterOf<'QueryBuilder'> = {
            component: 'QueryBuilder',
            name: 'builder',
            label: 'Segment',
            constraints: [{ name: 'email', label: 'Email', kind: 'text', operators: ['contains'] }],
            maxRules: 100,
            maxDepth: 5,
        };
        expect(indicatorOf(segment, { '0': { constraint: 'email', operator: 'contains', value: 'a' } }, {}, t)).toBe(
            'Segment',
        );
    });
});

describe('unreadFilters', () => {
    const received: Filter = { component: 'DateFilter', name: 'created_at', label: 'Received' };
    const rules = 'filter[builder][0][constraint]=gone&filter[builder][0][operator]=is_date';
    const builder: Filter = {
        component: 'QueryBuilder',
        name: 'builder',
        label: 'Rules',
        constraints: [],
        maxRules: 100,
        maxDepth: 5,
    };
    const filters: Filter[] = [stage, received, builder];
    const lost = (address: string, kept = {}, namespace?: string) =>
        unreadFilters({ filters, kept, namespace }, address, t, 'en');

    it('names the filters that the address gives a value and the server left out', () => {
        expect(lost(`/admin/posts?${rules}`)).toBe('table.filters.unread count=1 filters=Rules');
        expect(lost(`/admin/posts?${rules}&filter%5Bcreated_at%5D=soon`)).toBe(
            'table.filters.unread count=2 filters=Received and Rules',
        );
        expect(lost('/admin/posts?filter[stage][]=gone')).toBe('table.filters.unread count=1 filters=Stage');
    });

    it('says nothing of a filter that the server kept, one without a value or one that the table lacks', () => {
        expect(lost('/admin/posts')).toBeNull();
        expect(lost(`/admin/posts?${rules}`, { builder: {} })).toBeNull();
        expect(lost('/admin/posts?filter[]=&filter[stage][]=&filter[created_at]=+')).toBeNull();
        expect(lost('/admin/posts?filter[unknown]=1&filter[stage_id]=2')).toBeNull();
    });

    it('reads the filters of a table beside others by its namespace', () => {
        expect(lost('/admin/users/1?posts[filter][created_at]=soon', {}, 'posts')).toBe(
            'table.filters.unread count=1 filters=Received',
        );
        expect(lost('/admin/users/1?filter[created_at]=soon', {}, 'posts')).toBeNull();
    });
});

describe('createFilterLabels', () => {
    const author: FilterOf<'SelectFilter'> = {
        component: 'SelectFilter',
        name: 'author',
        label: 'Author',
        multiple: true,
        relationship: { name: 'author', titleAttribute: 'name' },
    };
    const featured: FilterOf<'TernaryFilter'> = { component: 'TernaryFilter', name: 'featured', label: 'Featured' };

    type Request = { url: string; params: { values: string[] }; signal: AbortSignal };

    // Answers each value's label as its name in capitals, unless `fails`.
    function server(fails = false) {
        const request = vi.fn(async ({ params }: Request) => {
            if (fails) throw new Error('offline');
            const found = params.values.map((value) => ({ value, label: value.toUpperCase() }));
            return { status: 200, data: JSON.stringify(found), headers: {} };
        });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        return request;
    }

    const options = (values: Record<string, string[] | string>) => ({
        filters: [stage, author, featured] as Filter[],
        values,
        optionsUrl: '/admin/posts',
        t: t as never,
    });

    afterEach(() => {
        vi.restoreAllMocks();
    });

    it("labels the options that the page carries, a ternary's JSON true and false among them, and asks for none", () => {
        const request = server();
        const labels = createFilterLabels(options({ stage: ['pitch'], featured: 'true' }));
        labels.start();
        expect(labels.getSnapshot()).toEqual({
            stage: { pitch: 'Pitch', ready: 'Ready' },
            author: {},
            featured: { '1': 'values.true', '0': 'values.false', true: 'values.true', false: 'values.false' },
        });
        expect(request).not.toHaveBeenCalled();
    });

    it("asks the filter's options for the chosen records' labels once it starts, and shows them", async () => {
        const request = server();
        const labels = createFilterLabels(options({ author: ['ada', 'grace'] }));
        const listener = vi.fn();
        labels.subscribe(listener);
        expect(request).not.toHaveBeenCalled();
        labels.start();
        await vi.waitFor(() => expect(labels.getSnapshot().author).toEqual({ ada: 'ADA', grace: 'GRACE' }));
        expect(listener).toHaveBeenCalled();
        expect(request).toHaveBeenCalledTimes(1);
        expect(request.mock.calls[0][0]).toMatchObject({
            url: '/admin/posts/filters/author/options',
            params: { values: ['ada', 'grace'] },
        });

        labels.setOptions(options({ author: ['ada', 'grace'] }));
        expect(request, 'a label it has is never asked again').toHaveBeenCalledTimes(1);
    });

    it('asks for the values that a change brings, dropping the read that it replaces', () => {
        const request = server();
        const labels = createFilterLabels(options({ author: ['ada'] }));
        labels.start();
        labels.setOptions(options({ author: ['ada', 'linus'] }));
        expect(request).toHaveBeenCalledTimes(2);
        expect(request.mock.calls[0][0].signal.aborted).toBe(true);
        expect(request.mock.calls[1][0].params.values).toEqual(['ada', 'linus']);
    });

    it("leaves a value whose label can't be loaded unlabelled, and asks nothing once stopped", async () => {
        const request = server(true);
        const labels = createFilterLabels(options({ author: ['ada'] }));
        const stop = labels.start();
        await vi.waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        expect(labels.getSnapshot().author).toEqual({});
        stop();
        expect(request.mock.calls[0][0].signal.aborted).toBe(true);
        labels.setOptions(options({ author: ['linus'] }));
        expect(request).toHaveBeenCalledTimes(1);
    });
});

it('waits for the user to stop writing a rule or the field of a form', () => {
    const plain = { component: 'QueryFilter', name: 'mine', label: 'Mine' } as Parameters<typeof hasFilterForm>[0];
    const withForm = { ...plain, form: { components: [] } } as unknown as typeof plain;
    expect([hasFilterForm(plain), hasFilterForm(withForm)]).toEqual([false, true]);
    expect([plain, withForm, { ...plain, component: 'QueryBuilder' } as unknown as Filter].map(isWritten)).toEqual([
        false,
        true,
        true,
    ]);
});
