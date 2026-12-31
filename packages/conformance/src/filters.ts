import type { Action, FilterValue, Resource } from '@halogenhq/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { SceneProps } from './case.gen';
import {
    announced,
    click,
    find,
    focus,
    get,
    inVietnamese,
    recordVisits,
    said,
    sayVietnamese,
    server,
    stage,
    type,
} from './harness';
import { posts, records } from './posts';
import type { Mount } from './scene';

const stages = {
    component: 'SelectFilter',
    name: 'stage',
    label: 'Stage',
    options: { draft: 'Draft', published: 'Published' },
};
const segment = {
    component: 'QueryBuilder',
    name: 'segment',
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
            options: [{ value: 'pending', label: 'Pending' }],
        },
        {
            name: 'confirmed_at',
            label: 'Confirmed',
            kind: 'date',
            operators: ['is_filled', 'is_date', 'is_range'],
        },
    ],
};

export type FiltersOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for how the user fills each kind of filter, beside a list that applies them as they change.
// `runTable` covers where a list shows its filters. The suite reads the visits that the panel asks Inertia's router
// for, and fails as `runCorpus` does, on a console error or an axe violation.
export function runFilters({ mount }: FiltersOptions): void {
    describe('a filter', { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const visits = recordVisits();
        const { requests, answers } = server();
        afterEach(() => localStorage.clear());

        const show = async (filters: object[], values: Record<string, FilterValue> = {}, page?: object, shown = {}) => {
            const table = { ...posts.table, filters, filtersLayout: 'beforeContent', ...shown };
            await scene.show({
                resourcePage: 'index',
                resource: { ...posts, table } as unknown as Resource,
                records,
                headerActions: [],
                props: { query: { filters: values }, page } as SceneProps,
            });
        };
        // What the list's last visit filters by.
        const applied = () =>
            [...(visits.at(-1)?.query ?? [])]
                .filter(([name]) => name.startsWith('filter'))
                .map((pair) => pair.join('='));
        const push = async (name: string) => click(await get('button', name));

        describe('of a range of dates', () => {
            const received = { component: 'DateFilter', name: 'received', label: 'Received' };

            it('labels each end, whose button opens the calendar on it', async () => {
                await show([received]);
                for (const label of ['From', 'To']) {
                    expect((await get('textbox', label)).getAttribute('placeholder')).toBe('MM/DD/YYYY');
                }
                await scene.audit();
                await push('Choose a date for To');
                await get('grid');
            });

            it('keeps the name of a range that moves with today, and shows the days that it stands for', async () => {
                await show([received]);
                await push('Choose a date for From');
                await push('Today');
                expect(applied()).toEqual(['filter[received]=today']);
                await scene.clear();
                await show([received], { received: 'this_year' });
                const year = new Date().getUTCFullYear();
                expect((await get<HTMLInputElement>('textbox', 'From')).value).toBe(`01/01/${year}`);
                expect((await get<HTMLInputElement>('textbox', 'To')).value).toBe(`12/31/${year}`);
                await find({ role: 'button', name: 'Remove Received: This year' });
                await push('Choose a date for From');
                expect((await get('button', 'This year')).getAttribute('aria-pressed')).toBe('true');
                expect((await get('button', 'Today')).getAttribute('aria-pressed')).toBe('false');
                await scene.audit();
            });
        });

        describe('of a choice', () => {
            it("searches its options, and says how many it finds in the panel's language", async () => {
                await show([{ ...stages, searchable: true }], {}, inVietnamese);
                await click(await screen.findByRole('button', { name: /^Stage/ }, { timeout: 5000 }));
                const search = await waitFor(() => screen.getAllByRole('combobox').at(-1)!);
                await type(search, 'pub');
                const one = sayVietnamese('controls.results', { count: 1 });
                await waitFor(() => expect(announced()).toContain(one), { timeout: 3000 });
                await type(search, 'zz');
                const none = sayVietnamese('forms.fields.select.empty');
                await waitFor(() => expect(announced()).toContain(none), { timeout: 3000 });
            });

            it('shows its choice at once, before the server names it', async () => {
                await show([{ ...stages, searchable: true }]);
                await push('Stage All');
                await click(await get('option', 'Published'));
                await get('button', 'Stage Published');
                expect(applied()).toEqual(['filter[stage]=published']);
            });

            it('marks the options that it takes several of', async () => {
                await show([{ ...stages, multiple: true }], { stage: ['draft'] });
                // The panel's own, beside the chip that opens it too.
                await click((await screen.findAllByRole('combobox', { name: /^Stage/ })).at(-1)!);
                const chosen = async (name: string) => (await get('option', name)).getAttribute('aria-selected');
                expect([await chosen('Draft'), await chosen('Published')]).toEqual(['true', 'false']);
            });
        });

        describe('of a form', () => {
            it('holds what the server decoded, and searches the options of a select under the filter', async () => {
                answers(() => [{ value: '8', label: 'Lan' }]);
                const reviewer = {
                    component: 'Select',
                    name: 'reviewer_id',
                    label: 'Reviewer',
                    relationship: { titleAttribute: 'name' },
                    searchable: true,
                };
                const review = {
                    component: 'QueryFilter',
                    name: 'review',
                    label: 'Review',
                    form: { components: [reviewer, { component: 'TextInput', name: 'days', label: 'Days' }] },
                };
                const forms = {
                    review: { values: { reviewer_id: 7, days: 5 }, optionLabels: { reviewer_id: 'Minh' } },
                };
                await show([review], { review: { reviewer_id: '7', days: '05' } }, { filterForms: forms });
                const select = await get<HTMLInputElement>('combobox', 'Reviewer');
                await waitFor(() => expect(select.value).toBe('Minh'));
                expect(await get('textbox', 'Days')).toHaveProperty('value', '5');
                expect(visits).toEqual([]);
                await click(select);
                await click(await get('option', 'Lan'));
                expect(requests.map(({ url }) => url)).toEqual([
                    '/admin/posts/filters/review/fields/reviewer_id/options',
                ]);
                await waitFor(() => expect(applied()).toContain('filter[review][reviewer_id]=8'));
            });
        });

        describe('of a relation manager', () => {
            // The related resource's own list may have no filter of the name.
            it("names its choice, and searches its options, at the manager's address", async () => {
                answers(({ url }) => [{ value: '8', label: url.includes('/author/') ? 'Lan' : 'Minh' }]);
                const select = {
                    component: 'Select',
                    name: 'reviewer_id',
                    label: 'Reviewer',
                    relationship: { titleAttribute: 'name' },
                    searchable: true,
                };
                const filters = [
                    {
                        component: 'SelectFilter',
                        name: 'author',
                        label: 'Author',
                        relationship: { titleAttribute: 'name' },
                        searchable: true,
                    },
                    { component: 'QueryFilter', name: 'review', label: 'Review', form: { components: [select] } },
                ];
                const attach: Action = { name: 'attach', label: 'Add existing', requiresConfirmation: false };
                const table = { ...posts.table, filters, filtersLayout: 'beforeContent', headerActions: [attach] };
                await scene.show({
                    resource: { ...posts, table } as unknown as Resource,
                    records,
                    props: { query: { filters: { author: '8' } } } as SceneProps,
                });
                const manager = '/admin/staff/1/relations/posts/filters';
                await waitFor(() => expect(requests.map(({ url }) => url)).toEqual([`${manager}/author/options`]));
                await push('Author Lan');
                await get('option', 'Lan');
                await click(await get('combobox', 'Reviewer'));
                await get('option', 'Minh');
                expect(new Set(requests.map(({ url }) => url))).toEqual(
                    new Set([`${manager}/author/options`, `${manager}/review/fields/reviewer_id/options`]),
                );
            });
        });

        describe('of rules', () => {
            const rule = (name: string) => get('group', name);
            const fieldOf = (shown: HTMLElement) => within(shown).getAllByRole('combobox')[0];
            const remove = (shown: HTMLElement) => click(within(shown).getByRole('button', { name: 'Remove rule' }));

            it('sends a rule once it says enough to filter', async () => {
                await show([segment]);
                await find({ text: 'No rules yet' });
                expect((await get('button', 'Add rule')).querySelector('svg'), 'its label says it alone').toBeNull();
                await push('Add rule');
                const email = within(await rule('Email'));
                expect(said(email.getByRole('combobox', { name: 'Condition' }))).toBe('contains');
                expect(visits).toEqual([]);
                await scene.audit();
                await type(email.getByRole('textbox', { name: 'Value' }), '@forge.dev');
                await waitFor(() =>
                    expect(applied()).toEqual([
                        'filter[segment][0][constraint]=email',
                        'filter[segment][0][operator]=contains',
                        'filter[segment][0][value]=@forge.dev',
                    ]),
                );
                await remove(await rule('Email'));
                await waitFor(() => expect(applied()).toEqual([]));
            });

            it('reads its rules back, and holds no more than its maximum', async () => {
                const pending = { constraint: 'status', operator: 'is', value: ['pending'] };
                const rules = {
                    '0': { constraint: 'confirmed_at', operator: 'is_filled.inverse' },
                    '1': { or: { '0': { '0': pending } } },
                };
                await show([segment], { segment: rules as unknown as FilterValue });
                expect(
                    within(await rule('Confirmed'))
                        .getAllByRole('combobox')
                        .map(said),
                ).toContain('is blank');
                expect(
                    within(await rule('Status'))
                        .getAllByRole('combobox')
                        .map(said),
                ).toContain('Pending');
                for (const button of screen.getAllByRole('button', { name: 'Add rule' })) {
                    expect(button.hasAttribute('disabled')).toBe(true);
                }
                expect(screen.queryByRole('button', { name: 'Add “or” groups' })).toBeNull();
            });

            it('keeps the days of a named range', async () => {
                const rules = { '0': { constraint: 'confirmed_at', operator: 'is_range' } };
                await show([segment], { segment: rules as unknown as FilterValue });
                const confirmed = within(await rule('Confirmed'));
                await click(confirmed.getByRole('combobox', { name: 'Value' }));
                await click(await get('option', 'Last 7 days'));
                await waitFor(() => expect(applied()).toContain('filter[segment][0][value]=last_7_days'));
                expect(said(confirmed.getByRole('combobox', { name: 'Condition' }))).toBe('is in the range');
                expect(said(confirmed.getByRole('combobox', { name: 'Value' }))).toBe('Last 7 days');
            });

            it('offers its “or” groups once, each of which starts with a rule', async () => {
                await show([segment]);
                await push('Add “or” groups');
                expect(screen.queryByRole('button', { name: 'Add “or” groups' })).toBeNull();
                expect(screen.getAllByRole('group', { name: 'Email' })).toHaveLength(1);
                await push('Add another group');
                expect(screen.getAllByRole('group', { name: 'Email' })).toHaveLength(2);
                await push('Remove “or” groups');
                await get('button', 'Add “or” groups');
            });

            it('gives the focus to a rule as it comes, and to the next one or Add rule as one goes', async () => {
                await show([segment]);
                const add = await get('button', 'Add rule');
                await click(add);
                await click(add);
                const [first, second] = screen.getAllByRole('group', { name: 'Email' });
                await waitFor(() => expect(document.activeElement).toBe(fieldOf(second)));
                await remove(first);
                await waitFor(() => expect(document.activeElement).toBe(fieldOf(second)));
                await remove(second);
                await waitFor(() => expect(document.activeElement).toBe(add));
            });

            it('keeps a rule and its focus in place as a rule before it goes', async () => {
                const rules = {
                    '0': { constraint: 'email', operator: 'contains', value: 'forge' },
                    '1': { constraint: 'confirmed_at', operator: 'is_filled' },
                };
                await show([segment], { segment: rules as unknown as FilterValue });
                const confirmed = fieldOf(await rule('Confirmed'));
                await focus(confirmed);
                await remove(await rule('Email'));
                expect(fieldOf(await rule('Confirmed'))).toBe(confirmed);
                expect(document.activeElement).toBe(confirmed);
            });
        });

        describe('of a link', () => {
            it('is named once the server left it out', async () => {
                const url = '/admin/posts?filter[segment][0][constraint]=gone&filter[stage]=draft';
                await show([segment, stages], { stage: 'draft' }, { url });
                await find({ text: "This filter couldn't be read, so it isn't applied: Segment" });
                await scene.audit();
            });
        });

        describe('in the toolbar', () => {
            const mine = { component: 'QueryFilter', name: 'mine', label: 'My posts', toggle: true };
            const promoted = [stages, mine].map((filter) => ({ ...filter, promoted: true }));
            const dropdown = { filtersLayout: 'dropdown' };

            it('counts with those that apply, after the label of their button', async () => {
                await show([stages, mine], { stage: 'draft', mine: '1' }, undefined, dropdown);
                expect(said(await get('button', /^Filters/))).toMatch(/^Filters ?2$/);
                await scene.clear();
                await show([stages, mine], {}, undefined, dropdown);
                expect(said(await get('button', /^Filters/))).toBe('Filters');
            });

            it('opens on a phone in a sheet, whose heading holds Reset and the one Close', async () => {
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
                await show([stages], { stage: 'draft' }, undefined, dropdown);
                await click(await get('button', /^Filters/));
                const sheet = within(await get('dialog', 'Filters'));
                const heading = sheet.getByRole('button', { name: 'Close' }).parentElement!;
                within(heading).getByRole('heading', { name: 'Filters' });
                within(heading).getByRole('button', { name: 'Reset' });
                await scene.audit();
            });

            it('says whether its panel above the list, and its section there, are open', async () => {
                const section = { kind: 'section', heading: 'Segment', collapsible: true, filters: ['stage'] };
                const above = { filtersLayout: 'aboveContentCollapsible', filtersFormSchema: [section] };
                await show([stages], {}, undefined, above);
                expect((await get('button', 'Hide filters')).getAttribute('aria-expanded')).toBe('true');
                const folds = await get('button', 'Segment');
                expect(folds.getAttribute('aria-expanded')).toBe('true');
                await click(folds);
                expect(folds.getAttribute('aria-expanded')).toBe('false');
                await push('Hide filters');
                expect((await get('button', 'Show filters')).getAttribute('aria-expanded')).toBe('false');
            });

            it('applies a choice at once beside the others, and gives the focus back as it is cleared', async () => {
                await show(promoted, { cover: '1' }, undefined, dropdown);
                await click(await get('combobox', 'Stage'));
                await click(await get('option', 'Draft'));
                expect(applied()).toEqual(expect.arrayContaining(['filter[cover]=1', 'filter[stage]=draft']));
                await scene.clear();
                await show(promoted, { stage: 'draft', mine: '1' }, undefined, dropdown);
                expect((await get('button', 'My posts')).getAttribute('aria-pressed')).toBe('true');
                // The toolbar's, before the chip that the styles hide where the toolbar has the room.
                await click((await find({ role: 'button', name: 'Remove Stage: Draft' }))[0]);
                expect(applied()).toEqual(['filter[mine]=1']);
                const select = screen.getAllByRole('combobox', { name: /^Stage/ })[0];
                await waitFor(() => expect(document.activeElement).toBe(select));
            });

            it("names a record that it chose while the list's records are on their way", async () => {
                answers(() => [{ value: '8', label: 'Lan' }]);
                const author = {
                    component: 'SelectFilter',
                    name: 'author',
                    label: 'Author',
                    relationship: { titleAttribute: 'name' },
                    searchable: true,
                    promoted: true,
                };
                await show([author], {}, undefined, dropdown);
                await push('Author');
                await click(await get('option', 'Lan'));
                expect(applied()).toEqual(['filter[author]=8']);
                visits.at(-1)!.options.onStart?.({} as never);
                await get('button', 'Remove Author: Lan');
            });

            it('opens the search of a filter that searches in one click', async () => {
                await show([{ ...promoted[0], searchable: true }], {}, undefined, dropdown);
                const button = await get('button', 'Stage');
                await click(button);
                await get('combobox', 'Search Stage');
                await click(await get('option', 'Published'));
                expect(applied()).toEqual(['filter[stage]=published']);
                await waitFor(() => expect(document.activeElement).toBe(button));
            });
        });
    });
}
