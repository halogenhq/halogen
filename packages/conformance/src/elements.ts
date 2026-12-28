import {
    layoutSlot,
    type Component,
    type CustomColumn,
    type HalogenFieldElement,
    type RenderHook,
    type RenderHookComponent,
    type Resource,
} from '@halogenhq/core';
import { registerHalogenElement } from '@halogenhq/core/registry';
import { http, router, type HttpRequestConfig } from '@inertiajs/core';
import { fireEvent, screen, waitFor } from '@testing-library/dom';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { tags } from '../elements';
import { find, get, said, stage } from './harness';
import type {
    ActionScene,
    CustomPageScene,
    FormScene,
    InfolistScene,
    ListScene,
    MenuScene,
    Mount,
    RenderHookScene,
    ResourcePageScene,
    WidgetsScene,
} from './scene';

// The `COMPONENT`s of the server's custom components.
const names = {
    field: 'ConformanceField',
    column: 'ConformanceColumn',
    entry: 'ConformanceEntry',
    widget: 'ConformanceWidget',
    hook: 'ConformanceHook',
    page: 'ConformancePage',
    filter: 'ConformanceFilter',
    layout: 'ConformanceLayout',
} as const;

const record = { id: 1, headline: 'Rust in production', reading_time: 7 };

// The field is live, and the callout shows while the headline is the one that the case types.
const field: FormScene = {
    operation: 'edit',
    record,
    form: {
        columns: { default: 1, md: 2 },
        components: [
            {
                component: names.field,
                custom: 'field',
                props: null,
                name: 'headline',
                label: 'Headline',
                required: false,
                helperText: 'As the front page shows it.',
                live: { onBlur: true },
            },
            {
                component: 'Callout',
                heading: 'Ready for the subeditor',
                visibleWhen: { op: 'eq', field: 'headline', value: 'Rust in practice' },
            },
        ],
    },
    props: { live: { url: '/admin/posts/form-state', action: 'update', key: '1' } },
};

const custom = (name: string, label: string): Component => ({
    component: names.field,
    custom: 'field',
    props: null,
    name,
    label,
    required: false,
});

// The byline is locked, and each stop of the tour has a city of its own.
const aroundField: FormScene = {
    operation: 'edit',
    record: {
        id: 1,
        headline: 'Rust in production',
        slug: 'rust-in-production',
        byline: 'Ada Lovelace',
        city: 'Berlin',
        stops: [
            { venue: 'Station', city: 'Leipzig' },
            { venue: 'Depot', city: 'Hamburg' },
        ],
    },
    form: {
        columns: { default: 1 },
        components: [
            custom('headline', 'Headline'),
            { component: 'TextInput', name: 'slug', label: 'Slug' },
            { component: 'TextInput', name: 'byline', label: 'Byline', disabled: true },
            { component: 'TextInput', name: 'city', label: 'City' },
            {
                component: 'Repeater',
                name: 'stops',
                label: 'Stops',
                columns: { default: 1 },
                children: [custom('venue', 'Venue'), { component: 'TextInput', name: 'city', label: 'Stop city' }],
            },
        ],
    },
};

const readingTime: CustomColumn = {
    component: names.column,
    custom: 'column',
    props: null,
    name: 'reading_time',
    label: 'Reading time',
    sortable: false,
    searchable: false,
    toggleable: false,
};

const resource: Resource = {
    v: 1,
    slug: 'posts',
    modelLabel: 'post',
    pluralModelLabel: 'posts',
    navigationLabel: 'Posts',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'headline',
    form: { columns: { default: 1, md: 2 }, components: [] },
    table: {
        columns: [readingTime],
        filters: [],
        filtersLayout: 'dropdown',
        filtersFormColumns: { default: 1, md: 2, '2xl': 3, '4xl': 4 },
        filtersFormWidth: 'sm',
        recordActions: [],
        toolbarActions: [],
        headerActions: [],
        paginationPageOptions: [10],
        defaultPaginationPageOption: 10,
        maxSelectableRecords: 1000,
    },
};

const column: ListScene = { resource, records: [record] };

// The page's lazy states hold the first record's reading time, and the second record's row waits for its own.
const lazyColumn: ListScene = {
    resource: { ...resource, table: { ...resource.table, columns: [{ ...readingTime, lazy: true }] } },
    records: [
        { id: 1, headline: 'Rust in production' },
        { id: 2, headline: 'Async traits' },
    ],
    props: { lazyStates: { '1': { reading_time: 7 } } },
};

// The query string's `filter[reading][min]=5` sets the filter.
const filter: ListScene = {
    resource: {
        ...resource,
        table: {
            ...resource.table,
            filtersLayout: 'aboveContent',
            filters: [
                {
                    component: names.filter,
                    custom: 'filter',
                    props: null,
                    name: 'reading',
                    label: 'Minimum reading time',
                    alwaysOn: true,
                },
            ],
        },
    },
    records: [record],
    props: { query: { filters: { reading: { min: '5' } } } },
};

const layout: FormScene = {
    operation: 'edit',
    record,
    form: {
        columns: { default: 1 },
        components: [
            {
                component: names.layout,
                custom: 'layout',
                props: { stamp: 'Hà Nội' },
                children: [
                    { component: 'TextInput', name: 'headline', label: 'Headline' },
                    { component: 'TextInput', name: 'reading_time', label: 'Reading time', type: 'number' },
                ],
            },
        ],
    },
};

const entry: InfolistScene = {
    record,
    infolist: {
        columns: { default: 1, md: 2 },
        components: [{ component: names.entry, custom: 'entry', props: null, name: 'headline', label: 'Headline' }],
    },
};

const widget: WidgetsScene = {
    widgets: [{ name: 'readers', component: names.widget, heading: 'Readers', eager: true }],
    data: { readers: { text: '1,204 readers this week' } },
};

const hook: RenderHookScene = {
    hook: 'contentBefore',
    renderHooks: [
        {
            hook: 'contentBefore',
            component: names.hook,
            props: { text: 'Renamed posts keep their links.' },
        },
    ],
};

function hooked(hook: RenderHook, text: string): RenderHookComponent {
    return { hook, component: names.hook, props: { text } };
}

const tableHooks: ListScene = {
    resource,
    records: [record],
    props: {
        renderHooks: [
            hooked('tableToolbarStart', 'Toolbar start'),
            hooked('tableToolbarEnd', 'Toolbar end'),
            hooked('tableRecordActionsBefore', 'Before the actions of'),
            hooked('tableRecordActionsAfter', 'After the actions of'),
        ],
    },
};

const emptyStateHook: ListScene = {
    resource,
    records: [],
    props: { renderHooks: [hooked('tableEmptyStateEnd', 'Import posts from a feed')] },
};

const formHooks: ResourcePageScene = {
    resourcePage: 'create',
    resource: {
        ...resource,
        form: {
            columns: { default: 1 },
            components: [{ component: 'TextInput', name: 'headline', label: 'Headline' }],
        },
    },
    headerActions: [],
    props: { renderHooks: [hooked('formStart', 'Form start'), hooked('formEnd', 'Form end')] },
};

const modalHooks: ActionScene = {
    actions: [
        {
            name: 'feature',
            label: 'Feature',
            requiresConfirmation: false,
            modalHeading: 'Feature the post',
            schema: [{ component: 'TextInput', name: 'note', label: 'Note' }],
        },
    ],
    open: 'feature',
    resource,
    record,
    props: {
        renderHooks: [
            hooked('actionModalContentBefore', 'Modal content before'),
            hooked('actionModalContentAfter', 'Modal content after'),
        ],
    },
};

const widgetHooks: WidgetsScene = {
    widgets: [{ name: 'latest-posts', component: 'TableWidget', heading: 'Latest posts', eager: true }],
    data: {
        'latest-posts': {
            resource,
            records: {
                current_page: 1,
                last_page: 1,
                per_page: 10,
                total: 1,
                from: 1,
                to: 1,
                links: [],
                path: '/admin/posts',
                first_page_url: '/admin/posts?page=1',
                last_page_url: '/admin/posts?page=1',
                next_page_url: null,
                prev_page_url: null,
                data: [record],
            },
            can: { '1': ['view'] },
            recordActions: {},
            query: {
                search: null,
                searchColumns: {},
                sort: [],
                group: null,
                page: 1,
                cursor: null,
                perPage: 10,
                filters: {},
                tab: null,
            },
            paginated: false,
        },
    },
    props: { renderHooks: [hooked('tableWidgetStart', 'Widget start'), hooked('tableWidgetEnd', 'Widget end')] },
};

const userMenuHooks: MenuScene = {
    menu: 'user',
    props: {
        renderHooks: [
            hooked('userMenuItemsBefore', 'Signed in with single sign-on'),
            hooked('userMenuItemsAfter', 'Plan: Newsroom'),
        ],
    },
};

const tenantMenuHooks: MenuScene = {
    menu: 'tenant',
    props: {
        renderHooks: [
            hooked('tenantMenuItemsBefore', 'Seats: 12 of 20'),
            hooked('tenantMenuItemsAfter', 'Renews on 1 March'),
        ],
    },
};

function precedes(first: Node, second: Node): boolean {
    return (first.compareDocumentPosition(second) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0;
}

const page: CustomPageScene = {
    page: {
        component: names.page,
        url: '/admin/briefing',
        props: {
            title: 'Briefing',
            maxContentWidth: null,
            props: { heading: "This week's briefing", summary: 'Three stories go out on Friday.' },
            headerActions: [
                {
                    name: 'refresh',
                    label: 'Refresh figures',
                    requiresConfirmation: true,
                    modalHeading: 'Refresh the figures?',
                    modalSubmitActionLabel: 'Refresh',
                },
            ],
        },
    },
};

function path(url: Parameters<typeof router.post>[0]): string {
    return new URL(typeof url === 'object' && 'url' in url ? url.url : url, location.href).pathname;
}

export type ElementsOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each kind of custom element that the panel hosts, with the fixtures of
// `@halogenhq/conformance/elements` as the server's custom components. Each test fails as `runCorpus`'s do, on a
// console error or an axe violation.
export function runElements({ mount }: ElementsOptions): void {
    for (const kind of Object.keys(names) as (keyof typeof names)[]) {
        registerHalogenElement(names[kind], tags[kind], () => import('../elements'));
    }
    const scene = stage(mount);

    describe('a custom element', { timeout: 20_000 }, () => {
        // The requests that the panel sends through Inertia's HTTP client, which every renderer's adapter shares, such
        // as a live field's state, which the server answers with no change.
        const requests: HttpRequestConfig[] = [];
        let client: ReturnType<typeof http.getClient>;
        beforeEach(() => {
            requests.length = 0;
            client = http.getClient();
            http.setClient({
                request: (config) => {
                    requests.push(config);
                    return Promise.resolve({ status: 200, data: '{}', headers: {} });
                },
            });
        });
        afterEach(() => http.setClient(client));

        it("as a field's control: labelled by the field, given its value, writing it, and sending it once left", async () => {
            await scene.show(field);
            const [control] = await find({ role: 'textbox', name: 'Headline' });
            expect(control.closest(tags.field), "the label names the element's control").not.toBeNull();
            expect((control as HTMLInputElement).value, 'the value arrives as a property').toBe('Rust in production');
            expect(control.getAttribute('aria-describedby'), 'the helper text describes the control').toBeTruthy();

            fireEvent.input(control, { target: { value: 'Rust in practice' } });
            await find({ text: 'Ready for the subeditor' });
            expect(requests, 'a live field that sends on blur waits for the user to leave it').toEqual([]);

            fireEvent.focusOut(control);
            await waitFor(() => expect(requests).toHaveLength(1));
            const [state] = requests;
            expect(path(state.url)).toBe('/admin/posts/form-state');
            expect(state.data).toMatchObject({
                field: 'headline',
                state: { headline: 'Rust in practice' },
            });
            await scene.audit();
        });

        it("as a field's control: given its options, which ask the field's options route as a select does", async () => {
            await scene.show(field);
            const [control] = await find({ role: 'textbox', name: 'Headline' });
            const options = control.closest<HalogenFieldElement>(tags.field)?.options;
            expect(options, 'the options arrive as a property').toBeDefined();
            await options!.search('rust');
            await options!.labels(['7']);
            const route = expect.stringMatching(/\/fields\/headline\/options$/);
            expect(requests.map((request) => [request.method, path(request.url), request.params])).toEqual([
                ['get', route, { search: 'rust' }],
                ['get', route, { values: ['7'] }],
            ]);
        });

        it("as a field's control: given its upload, which sends a file through the panel's upload route", async () => {
            await scene.show(field);
            const [control] = await find({ role: 'textbox', name: 'Headline' });
            const upload = control.closest<HalogenFieldElement>(tags.field)?.upload;
            expect(upload, 'the upload arrives as a property').toBeTypeOf('function');
        });

        it("as a field's control: given its form, which reads and writes the other fields", async () => {
            await scene.show(aroundField);
            const [control] = await find({ role: 'textbox', name: 'Headline' });
            const { form } = control.closest<HalogenFieldElement>(tags.field)!;
            expect(form, 'the form arrives as a property').toBeDefined();
            expect(form!.operation).toBe('edit');
            expect(form!.get('slug')).toBe('rust-in-production');

            const seen: unknown[] = [];
            const stop = form!.subscribe(() => seen.push(form!.get('slug')));
            form!.set('slug', 'rust-in-practice');
            const [slug] = await find({ role: 'textbox', name: 'Slug' });
            await waitFor(() => expect((slug as HTMLInputElement).value).toBe('rust-in-practice'));
            expect(seen.at(-1), 'and tells of a change').toBe('rust-in-practice');
            stop();
            seen.length = 0;
            fireEvent.input(slug, { target: { value: 'rust' } });
            await waitFor(() => expect(form!.get('slug'), "the user's own").toBe('rust'));
            expect(seen, 'until it is stopped').toEqual([]);
        });

        it("as a field's control: given a form that keeps the value of a locked field", async () => {
            await scene.show(aroundField);
            const [control] = await find({ role: 'textbox', name: 'Headline' });
            const { form } = control.closest<HalogenFieldElement>(tags.field)!;
            form!.set('byline', 'Grace Hopper');
            form!.set('unlisted', 'value');
            expect(form!.get('byline')).toBe('Ada Lovelace');
            expect(form!.get('unlisted'), 'nor does it add one that the form lacks').toBeUndefined();
        });

        it("as a control in a list's item: given the item's form", async () => {
            await scene.show(aroundField);
            const venues = await find({ role: 'textbox', name: 'Venue' });
            const forms = venues.map((venue) => venue.closest<HalogenFieldElement>(tags.field)!.form!);
            expect(forms.map((form) => form.get('city'))).toEqual(['Leipzig', 'Hamburg']);
            forms[1].set('city', 'Bremen');
            expect(forms.map((form) => form.get('city'))).toEqual(['Leipzig', 'Bremen']);
            const cities = await find({ role: 'textbox', name: 'Stop city' });
            await waitFor(() =>
                expect(cities.map((city) => (city as HTMLInputElement).value)).toEqual(['Leipzig', 'Bremen']),
            );
            const [around] = await find({ role: 'textbox', name: 'City' });
            expect((around as HTMLInputElement).value, "the form's own field keeps its value").toBe('Berlin');
        });

        it("as a table's cell: given the record's value", async () => {
            await scene.show(column);
            await find({ role: 'columnheader', name: 'Reading time' });
            const [cell] = await find({ role: 'cell', name: '7' });
            expect(cell.querySelector(tags.column)).not.toBeNull();
            await scene.audit();
        });

        it("as a lazy table's cell: in place of a placeholder, once the page's lazy states hold the value", async () => {
            await scene.show(lazyColumn);
            const [cell] = await find({ role: 'cell', name: '7' });
            expect(cell.querySelector(tags.column)).not.toBeNull();
            const [waiting] = await find({
                role: 'cell',
                name: { message: 'table.lazy_value', replace: { label: 'Reading time' } },
            });
            expect(waiting.querySelector(tags.column), 'the element waits for its value').toBeNull();
            await scene.audit();
        });

        it("as a filter's control: labelled by the filter, given its value, and filtering the list", async () => {
            const visits = vi.spyOn(router, 'get').mockImplementation(() => {});
            await scene.show(filter);
            const [control] = await find({ role: 'textbox', name: 'Minimum reading time' });
            expect(control.closest(tags.filter), "the filter's label names the element's control").not.toBeNull();
            expect((control as HTMLInputElement).value, 'the value arrives as a property').toBe('5');
            fireEvent.input(control, { target: { value: '10' } });
            await waitFor(() => expect(visits).toHaveBeenCalled());
            await scene.audit();
        });

        it('as a layout: holding the fields in its slots, each labelled and given its value', async () => {
            await scene.show(layout);
            const [headline] = await find({ role: 'textbox', name: 'Headline' });
            expect(headline.closest(tags.layout), 'the field is a child of the layout element').not.toBeNull();
            expect(headline.closest('[slot]')?.getAttribute('slot')).toBe(layoutSlot(0));
            expect((headline as HTMLInputElement).value).toBe('Rust in production');
            const [reading] = await find({ role: 'spinbutton', name: 'Reading time' });
            expect(reading.closest('[slot]')?.getAttribute('slot')).toBe(layoutSlot(1));
            await scene.audit();
        });

        it("as an entry: given the record's value, under the entry's label", async () => {
            await scene.show(entry);
            await find({ text: 'Headline' });
            const [value] = await find({ text: 'Rust in production' });
            expect(value.tagName.toLowerCase()).toBe(tags.entry);
            await scene.audit();
        });

        it("as a widget: given the widget's data, under its heading", async () => {
            await scene.show(widget);
            await find({ role: 'heading', name: 'Readers' });
            const [text] = await find({ text: '1,204 readers this week' });
            expect(text.tagName.toLowerCase()).toBe(tags.widget);
            await scene.audit();
        });

        it("in a render hook: given the hook component's props", async () => {
            await scene.show(hook);
            const [text] = await find({ text: 'Renamed posts keep their links.' });
            expect(text.tagName.toLowerCase()).toBe(tags.hook);
            await scene.audit();
        });

        it('in a render hook: on the pages of its resources and of its kinds of page alone', async () => {
            const placed = (text: string, scope: Partial<RenderHookComponent>) => ({
                ...hooked('pageHeaderHeadingAfter', text),
                ...scope,
            });
            await scene.show({
                ...formHooks,
                resourcePage: 'edit',
                record,
                props: {
                    renderHooks: [
                        placed('On its Edit page', { resources: ['posts'], pages: ['Halogen/Resources/Edit'] }),
                        placed('On its list', { resources: ['posts'], pages: ['Halogen/Resources/Index'] }),
                        placed('On tags', { resources: ['tags'] }),
                        placed('On every page', {}),
                    ],
                },
            });
            const [first] = await find({ text: 'On its Edit page' });
            const [last] = await find({ text: 'On every page' });
            expect(precedes(first, last), 'in the order of the panel').toBe(true);
            expect(screen.queryByText('On its list')).toBeNull();
            expect(screen.queryByText('On tags')).toBeNull();
        });

        it("in a render hook: named in an alert when the page doesn't have it", async () => {
            const reported = vi.spyOn(window, 'reportError').mockImplementation(() => {});
            await scene.show({
                ...hook,
                renderHooks: [{ hook: 'contentBefore', component: 'NeverRegistered', props: {} }],
            });
            expect(said(await get('alert'))).toContain('NeverRegistered');
            reported.mockRestore();
        });

        it("in a table's render hooks: its toolbar's ends, and beside each row's actions with its key", async () => {
            await scene.show(tableHooks);
            const [start] = await find({ text: 'Toolbar start' });
            const [end] = await find({ text: 'Toolbar end' });
            const [before] = await find({ text: 'Before the actions of 1' });
            const [after] = await find({ text: 'After the actions of 1' });
            const row = before.closest('[data-halogen-table-row]');
            expect(row, "each row's hooks are in its row").not.toBeNull();
            expect(after.closest('[data-halogen-table-row]')).toBe(row);
            expect(precedes(before, after)).toBe(true);
            for (const toolbar of [start, end]) {
                expect(toolbar.closest('[data-halogen-table-row]'), 'the toolbar is above the rows').toBeNull();
                expect(precedes(toolbar, row!)).toBe(true);
            }
            expect(precedes(start, end)).toBe(true);
            await scene.audit();
        });

        it("in a table's empty state: at its end", async () => {
            await scene.show(emptyStateHook);
            const [hook] = await find({ text: 'Import posts from a feed' });
            expect(hook.closest('[data-halogen-empty-state]')).not.toBeNull();
            await scene.audit();
        });

        it("in a form's render hooks: at its start and its end, around its fields", async () => {
            await scene.show(formHooks);
            const [start] = await find({ text: 'Form start' });
            const [end] = await find({ text: 'Form end' });
            const [field] = await find({ role: 'textbox', name: 'Headline' });
            expect(start.closest('form')).not.toBeNull();
            expect(end.closest('form')).toBe(start.closest('form'));
            expect(precedes(start, field) && precedes(field, end)).toBe(true);
            await scene.audit();
        });

        it("in an action modal's render hooks: around its form", async () => {
            await scene.show(modalHooks);
            const [modal] = await find({ role: 'dialog', name: 'Feature the post' });
            const [before] = await find({ text: 'Modal content before' });
            const [after] = await find({ text: 'Modal content after' });
            const [field] = await find({ role: 'textbox', name: 'Note' });
            expect(modal.contains(before) && modal.contains(after)).toBe(true);
            expect(precedes(before, field) && precedes(field, after)).toBe(true);
            await scene.audit();
        });

        it("in a table widget's render hooks: at its start and its end, around its table", async () => {
            await scene.show(widgetHooks);
            const [start] = await find({ text: 'Widget start' });
            const [end] = await find({ text: 'Widget end' });
            const widget = start.closest('[data-halogen-widget]');
            expect(widget, 'the hooks are in the widget').not.toBeNull();
            expect(end.closest('[data-halogen-widget]')).toBe(widget);
            const [cell] = await find({ role: 'cell', name: '7' });
            expect(precedes(start, cell) && precedes(cell, end)).toBe(true);
            await scene.audit();
        });

        it("in the user menu's render hooks: before and after its items, inside the menu", async () => {
            await scene.show(userMenuHooks);
            const [trigger] = await find({ role: 'button', name: 'Ada Lovelace ada@example.com' });
            fireEvent.click(trigger);
            const [menu] = await find({ role: 'menu' });
            const [before] = await find({ text: 'Signed in with single sign-on' });
            const [after] = await find({ text: 'Plan: Newsroom' });
            const [profile] = await find({ role: 'menuitem', name: 'Profile' });
            expect(menu.contains(before) && menu.contains(after)).toBe(true);
            expect(precedes(before, profile) && precedes(profile, after)).toBe(true);
            await scene.audit();
        });

        it("in the tenant menu's render hooks: before its tenants and after its items", async () => {
            await scene.show(tenantMenuHooks);
            const [trigger] = await find({ role: 'button', name: 'The Forge' });
            fireEvent.click(trigger);
            const [menu] = await find({ role: 'dialog' });
            const [before] = await find({ text: 'Seats: 12 of 20' });
            const [after] = await find({ text: 'Renews on 1 March' });
            const [masthead] = await find({ role: 'link', name: 'Masthead' });
            expect(menu.contains(before) && menu.contains(after)).toBe(true);
            expect(precedes(before, masthead) && precedes(masthead, after)).toBe(true);
            await scene.audit();
        });

        it("as a custom page: titled by its halogen-layout, under a header of the page's actions, which run", async () => {
            // An action runs as a visit of Inertia's router, which a page without a server leaves unsent.
            const visits = vi.spyOn(router, 'post').mockImplementation(() => {});
            await scene.show(page);
            await find({ text: 'Three stories go out on Friday.' });
            await screen.findByRole('heading', { name: "This week's briefing", level: 1 }, { timeout: 5000 });
            const [trigger] = await find({ role: 'button', name: 'Refresh figures' });
            fireEvent.click(trigger);
            await find({ role: 'alertdialog', name: 'Refresh the figures?' });
            const [submit] = await find({ role: 'button', name: 'Refresh' });
            fireEvent.click(submit);
            await waitFor(() =>
                expect(visits.mock.calls.map(([url]) => path(url))).toContain('/admin/briefing/actions/refresh'),
            );
            await scene.audit();
        });
    });
}
