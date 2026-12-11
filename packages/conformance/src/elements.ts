import type { Resource } from '@halogenhq/core';
import { registerHalogenElement } from '@halogenhq/core/registry';
import { http, router, type HttpRequestConfig } from '@inertiajs/core';
import { fireEvent, screen, waitFor } from '@testing-library/dom';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { tags } from '../elements';
import { find, stage } from './harness';
import type {
    CustomPageScene,
    FormScene,
    InfolistScene,
    ListScene,
    Mount,
    RenderHookScene,
    WidgetsScene,
} from './scene';

/** The names that the server's custom components give the element fixtures, as their `COMPONENT`. */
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

/**
 * A form with a live field whose control is the field element, which sends the form's state once the user leaves it,
 * and a callout shown while the headline is the one the case types.
 */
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
        columns: [
            {
                component: names.column,
                custom: 'column',
                props: null,
                name: 'reading_time',
                label: 'Reading time',
                sortable: false,
                searchable: false,
                toggleable: false,
            },
        ],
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

/** A list whose filter above it is the filter element, which the query string's `filter[reading][min]=5` sets. */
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

/** A form whose layout element holds two fields, each in a slot of its own. */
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

/** The path of a request's or a visit's `url`. */
function path(url: Parameters<typeof router.post>[0]): string {
    return new URL(typeof url === 'object' && 'url' in url ? url.url : url, location.href).pathname;
}

export type ElementsOptions = {
    /** The renderer's binding, which renders each case's scene. */
    mount: Mount;
};

/**
 * Registers a Vitest test for each kind of custom element that the panel hosts, with the fixtures of
 * `@halogenhq/conformance/elements` registered as the server's custom components: a field's label names the element's
 * control, its value arrives as a property, `halogen-change` writes the form's value and `focusout` sends a live
 * field's state; a column's and an entry's value show; a widget's and a render hook's props arrive; and a custom
 * page's `halogen-layout` sets its title, and its header shows the actions from its props, whose modal opens and runs;
 * a filter's label names the element's control, its value arrives as a property and `halogen-change` filters the list;
 * and a layout places the fields it holds, which the panel renders in its slots.
 * Each test fails as `runCorpus`'s do, on a console error or an axe violation.
 */
export function runElements({ mount }: ElementsOptions): void {
    for (const kind of Object.keys(names) as (keyof typeof names)[]) {
        registerHalogenElement(names[kind], tags[kind], () => import('../elements'));
    }
    const scene = stage(mount);
    // The requests that the panel sends through Inertia's HTTP client, which every renderer's adapter shares, such as a
    // live field's state, which the server answers with no change.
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

    describe('a custom element', { timeout: 20_000 }, () => {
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

        it("as a table's cell: given the record's value", async () => {
            await scene.show(column);
            await find({ role: 'columnheader', name: 'Reading time' });
            const [cell] = await find({ role: 'cell', name: '7' });
            expect(cell.querySelector(tags.column)).not.toBeNull();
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
            expect(headline.closest('[slot]')?.getAttribute('slot')).toBe('child-0');
            expect((headline as HTMLInputElement).value).toBe('Rust in production');
            const [reading] = await find({ role: 'spinbutton', name: 'Reading time' });
            expect(reading.closest('[slot]')?.getAttribute('slot')).toBe('child-1');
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
