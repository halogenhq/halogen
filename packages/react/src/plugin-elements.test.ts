// @vitest-environment jsdom
import { registerHalogenElement } from '@halogenhq/core/registry';
import { tags } from '@halogenhq/conformance/elements';
import { runPluginElements } from '@halogenhq/conformance/plugin';

/*
 * `@halogenhq/conformance/plugin` over the package's own element fixtures, registered as a plugin's module registers
 * its elements: the suite that a plugin runs in its own tests, with no renderer, passes elements that keep the element
 * contract, as the renderer's own element cases show they do.
 */

const fixtures = () => import('@halogenhq/conformance/elements');

runPluginElements({
    load: async () => {
        registerHalogenElement('RedirectsField', tags.field, fixtures);
        registerHalogenElement('RedirectsFilter', tags.filter, fixtures);
        registerHalogenElement('RedirectsLayout', tags.layout, fixtures);
        registerHalogenElement('RedirectsColumn', tags.column, fixtures);
        registerHalogenElement('RedirectsWidget', tags.widget, fixtures);
        registerHalogenElement('RedirectsNotice', tags.hook, fixtures);
        registerHalogenElement('RedirectsPage', tags.page, fixtures);
    },
    cases: [
        {
            name: "a field's control, labelled, described and writing its value",
            kind: 'field',
            component: 'RedirectsField',
            label: 'Target URL',
            helperText: 'Where the old link sends its readers.',
            props: { value: '/posts/rust-in-production', error: 'The target must start with a slash.' },
            input: { value: '/posts/rust-in-practice', detail: '/posts/rust-in-practice' },
        },
        {
            name: "a filter's control, labelled by the filter and writing its value",
            kind: 'filter',
            component: 'RedirectsFilter',
            label: 'Minimum hits',
            props: {
                filter: {
                    component: 'RedirectsFilter',
                    custom: 'filter',
                    props: null,
                    name: 'hits',
                    label: 'Minimum hits',
                },
                value: { min: '10' },
            },
            input: { value: '100', detail: { min: '100' } },
        },
        {
            name: 'a layout, placing each child in its slot',
            kind: 'layout',
            component: 'RedirectsLayout',
            props: {
                component: {
                    component: 'RedirectsLayout',
                    custom: 'layout',
                    props: { stamp: 'Old links' },
                    children: [],
                },
            },
            children: ['Every renamed post keeps its old link.', 'A redirect counts its hits.'],
            expect: [{ text: 'Every renamed post keeps its old link.' }, { text: 'A redirect counts its hits.' }],
        },
        {
            name: "a column's cell, showing the record's value",
            kind: 'column',
            component: 'RedirectsColumn',
            props: {
                column: {
                    component: 'RedirectsColumn',
                    custom: 'column',
                    props: null,
                    name: 'hits',
                    label: 'Hits',
                    sortable: false,
                    searchable: false,
                    toggleable: false,
                },
                value: 1204,
                record: { id: 1, hits: 1204 },
            },
            expect: [{ text: '1204' }],
        },
        {
            name: 'a widget, showing its data',
            kind: 'widget',
            component: 'RedirectsWidget',
            props: {
                widget: { name: 'redirects', component: 'RedirectsWidget', heading: 'Redirects' },
                data: { text: '42 redirects this week' },
            },
            expect: [{ text: '42 redirects this week' }],
        },
        {
            name: "a render hook's component, showing its props",
            kind: 'hook',
            component: 'RedirectsNotice',
            props: { props: { text: 'Renamed posts keep their links.' } },
            expect: [{ text: 'Renamed posts keep their links.' }],
        },
        {
            name: 'a custom page, titled through halogen-layout',
            kind: 'page',
            component: 'RedirectsPage',
            props: {
                pageTitle: 'Redirects',
                props: { heading: 'Old links', summary: 'Every renamed post keeps its old link.' },
            },
            layout: { title: 'Old links' },
            expect: [{ text: 'Every renamed post keeps its old link.' }],
        },
    ],
});
